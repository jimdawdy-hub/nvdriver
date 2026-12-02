//! Kernel-side video memory and page tables for discrete GPUs run by GSP-RM.
//!
//! With GSP-RM, NVIDIA's kernel side keeps client video memory, page tables and CPU mappings; GSP-RM keeps the
//! engines. This is that memory side (NVIDIA: `gpu_gspclient.c`, `kern_bus_gm107.c`, `kern_gmmu_tu102.c`; nouveau
//! `r535_bar_bar1_init`, `r535_mmu_vaspace_new`):
//!  - facts from `GET_GSP_STATIC_INFO`: the FB regions, GSP-RM's BAR1 / BAR2 root page directories, its internal
//!    client / device / subdevice, the GPU UUID, the engines exposed;
//!  - video memory reached through the BAR0 PRAMIN window, selected by PBUS on GA102 or XAL on GB206;
//!  - an allocator for kernel-side objects at the top of the client heap (page tables, instance blocks, context
//!    buffers): 4 KiB pages, first fit in a bitmap, returned with their objects;
//!  - the BAR1 window maps complete 2 MiB VRAM pages under the GPU's MMU v2 or v3 root;
//!  - TLB invalidates through `NV_VIRTUAL_FUNCTION_PRIV_MMU_INVALIDATE` (`kgmmuCommitTlbInvalidate_TU102`);
//!  - VA spaces whose page tables the kernel side owns, with GSP-RM's server-reserved range.
//!
//! Callers hold the RM API node's lock, or are the boot before the GPU is published.
use core::ffi::c_void;

use crate::ga10x_gsp::{Bytes, Regs, EINVAL, EIO, ENOMEM, ENOSPC, ETIMEDOUT};
use nv_rs_core::gpu::{
    chip_arch::{ArchFamily, BootId},
    ga10x_gsp as fw,
};
use nv_rs_core::uvm::{mmu_v3::Aperture, page_table::PageTableFormat, va_space::Protection};

unsafe extern "C" {
    fn nv_rs_ga10x_bar0_fill32(pci: *mut c_void, offset: u64, value: u32, count: u32) -> i32;
    fn nv_rs_pci_bar1_map(pci: *mut c_void, offset: u64, bytes: u64) -> i32;
    fn nv_rs_pci_bar1_unmap(pci: *mut c_void);
    fn nv_rs_pci_bar1_read32(pci: *mut c_void, offset: u64, value: *mut u32) -> i32;
    fn nv_rs_pci_bar1_write32(pci: *mut c_void, offset: u64, value: u32) -> i32;
}

const PBUS_BAR0_WINDOW: u32 = 0x1700;
const PRAMIN: u32 = 0x70_0000;
const VF_MMU_INVALIDATE_PDB: u32 = 0xb8_0000 + 0x30a0;
const VF_MMU_INVALIDATE_UPDB: u32 = 0xb8_0000 + 0x30a4;
const VF_MMU_INVALIDATE: u32 = 0xb8_0000 + 0x30b0;

/// Kernel-side video memory: 512 MiB at the top of the client heap.
pub(crate) const INTERNAL_BYTES: u64 = 512 << 20;
const INTERNAL_PAGES: usize = (INTERNAL_BYTES >> 12) as usize;

/// `SPLIT_VAS_SERVER_RM_MANAGED_VA_START` / `_SIZE`: GSP-RM's range in a kernel-managed VA space.
pub(crate) const SPLIT_VAS_START: u64 = 0x1_0000_0000;
pub(crate) const SPLIT_VAS_SIZE: u64 = 0x2000_0000;

/// The memory side of one GA10x GPU. Valid all-zero.
pub(crate) struct Ga10xMem {
    pub regs: Regs,
    pub info: fw::StaticInfo,
    pub bar1_phys: u64,
    pub bar1_size: u64,
    pub format: PageTableFormat,
    window_register: u32,
    window_mask: u32,
    bar1_tables: u64,
    bar1_tables_bytes: u64,
    bar1_saved_entry: u64,
    /// User video memory nvdriver's allocator hands out: [heap_base, client_last].
    pub client_last: u64,
    pub int_floor: u64,
    pub int_top: u64,
    map: *mut u64,
    pub int_used: u64,
    pub int_peak: u64,
    /// VRAM [0, bar1_mapped) is at BAR1 [0, bar1_mapped).
    pub bar1_mapped: u64,
    gb206_doorbell: bool,
}

impl Ga10xMem {
    #[inline(never)]
    pub fn init(
        &mut self,
        pci: *mut c_void,
        info: fw::StaticInfo,
        boot_id: BootId,
        bar1_phys: u64,
        bar1_size: u64,
    ) -> Result<(), i32> {
        let profile = boot_id.profile().ok_or(EINVAL)?;
        self.format = PageTableFormat::for_mmu(profile.mmu_format).ok_or(EINVAL)?;
        (self.window_register, self.window_mask) = match profile.family {
            // kbusWriteBAR0WindowBase_GB100 + kbusConstructXalApertures_GH100.
            // XAL 0x10f000 + NV_XAL_EP_ZB_BAR0_WINDOW 0xd40, BASE 22:0.
            ArchFamily::Blackwell1 | ArchFamily::Blackwell2 if profile.boot42_impl < 0xb => {
                (0x10_fd40, 0x7f_ffff)
            }
            ArchFamily::Hopper => (0x10_fd40, 0x3f_ffff),
            _ if self.format == PageTableFormat::V2 => (PBUS_BAR0_WINDOW, u32::MAX),
            _ => return Err(EINVAL),
        };
        self.regs = Regs(pci);
        self.info = info;
        self.bar1_phys = bar1_phys;
        self.bar1_size = bar1_size;
        self.gb206_doorbell = boot_id.chip_id == 0x1b6;
        let heap_end = info.heap_limit.checked_add(1).ok_or(EINVAL)?;
        let heap = heap_end.checked_sub(info.heap_base).ok_or(EINVAL)?;
        if heap < 2 * INTERNAL_BYTES {
            return Err(ENOSPC);
        }
        self.int_top = heap_end & !0x1f_ffff;
        self.int_floor = self.int_top - INTERNAL_BYTES;
        self.client_last = self.int_floor - 1;
        let p = crate::ga10x_gsp::alloc_zeroed(INTERNAL_PAGES / 8).cast::<u64>();
        if p.is_null() {
            return Err(ENOMEM);
        }
        self.map = p;
        Ok(())
    }

    pub fn fini(&mut self) {
        if self.bar1_tables != 0 {
            let _ = self.restore_bar1();
        }
        if !self.map.is_null() {
            crate::ga10x_gsp::free(self.map.cast());
            self.map = core::ptr::null_mut();
        }
    }

    // ---- video memory through the BAR0 window ----

    /// Points the 1 MiB window at `fb` (64 KiB steps); returns the BAR0 offset of `fb`.
    fn window(&self, fb: u64) -> u32 {
        let current = self.regs.rd(self.window_register);
        let want = (current & !self.window_mask) | ((fb >> 16) as u32 & self.window_mask);
        if current != want {
            self.regs.wr(self.window_register, want);
            let _ = self.regs.rd(self.window_register);
        }
        PRAMIN + (fb & 0xffff) as u32
    }

    pub fn rd32(&self, fb: u64) -> u32 {
        let a = self.window(fb);
        self.regs.rd(a)
    }

    pub fn wr32(&self, fb: u64, v: u32) {
        let a = self.window(fb);
        self.regs.wr(a, v);
    }

    pub fn rd64(&self, fb: u64) -> u64 {
        let a = self.window(fb);
        u64::from(self.regs.rd(a)) | u64::from(self.regs.rd(a + 4)) << 32
    }

    pub fn wr64(&self, fb: u64, v: u64) {
        let a = self.window(fb);
        self.regs.wr(a, v as u32);
        self.regs.wr(a + 4, (v >> 32) as u32);
    }

    /// `bytes` (4-byte multiple) of `v` from `fb`.
    #[inline(never)]
    pub fn fill(&self, mut fb: u64, v: u32, mut bytes: u64) -> Result<(), i32> {
        while bytes > 0 {
            let a = self.window(fb);
            let n = bytes.min(0x10_0000 - (fb & 0xffff));
            let rc =
                unsafe { nv_rs_ga10x_bar0_fill32(self.regs.0, u64::from(a), v, (n / 4) as u32) };
            if rc != 0 {
                return Err(rc);
            }
            fb += n;
            bytes -= n;
        }
        Ok(())
    }

    // ---- kernel-side video memory: 4 KiB pages, first fit ----

    fn bit(&self, i: usize) -> bool {
        unsafe { *self.map.add(i / 64) >> (i % 64) & 1 != 0 }
    }

    fn set_bits(&mut self, start: usize, n: usize, on: bool) {
        for i in start..start + n {
            let w = unsafe { &mut *self.map.add(i / 64) };
            if on {
                *w |= 1 << (i % 64);
            } else {
                *w &= !(1 << (i % 64));
            }
        }
    }

    /// `size` bytes at an address aligned to `align` (a power of two), zeroed; `None` when the area is full.
    #[inline(never)]
    pub fn alloc(&mut self, size: u64, align: u64) -> Option<u64> {
        if self.map.is_null() || size == 0 {
            return None;
        }
        let n = (fw::align_up(size, 0x1000) >> 12) as usize;
        let step = (align.max(0x1000).next_power_of_two() >> 12) as usize;
        // the first page index whose address is aligned
        let floor_page = (self.int_floor >> 12) as usize;
        let r = (step - floor_page % step) % step;
        let mut i = r;
        while i + n <= INTERNAL_PAGES {
            match (i..i + n).find(|&k| self.bit(k)) {
                None => {
                    self.set_bits(i, n, true);
                    self.int_used += (n as u64) << 12;
                    self.int_peak = self.int_peak.max(self.int_used);
                    let pa = self.int_floor + ((i as u64) << 12);
                    if self.fill(pa, 0, (n as u64) << 12).is_err() {
                        self.free(pa, size);
                        return None;
                    }
                    return Some(pa);
                }
                Some(used) => {
                    // the first aligned index past the used page
                    let next = used + 1;
                    i = next + (r + step - next % step) % step;
                }
            }
        }
        crate::ga10x_gsp::error(
            self.regs.0,
            b"kernel-side video memory full (in use, wanted)\0",
            self.int_used,
            size,
            0,
            0,
        );
        None
    }

    /// Returns pages to the area; a range outside it or with free pages in it is refused (logged).
    #[inline(never)]
    pub fn free(&mut self, pa: u64, size: u64) {
        if pa == 0 || size == 0 || self.map.is_null() {
            return;
        }
        let size = fw::align_up(size, 0x1000);
        if pa < self.int_floor || pa + size > self.int_top || pa & 0xfff != 0 {
            crate::ga10x_gsp::error(
                self.regs.0,
                b"kernel-side free outside the area (pa, size)\0",
                pa,
                size,
                0,
                0,
            );
            return;
        }
        let start = ((pa - self.int_floor) >> 12) as usize;
        let n = (size >> 12) as usize;
        if (start..start + n).any(|k| !self.bit(k)) {
            crate::ga10x_gsp::error(
                self.regs.0,
                b"kernel-side free of pages not allocated (pa, size)\0",
                pa,
                size,
                0,
                0,
            );
            return;
        }
        self.set_bits(start, n, false);
        self.int_used -= size;
    }

    // ---- TLB ----

    fn invalidate_wait(&self) -> Result<(), i32> {
        if crate::ga10x_gsp::poll_busy(200_000, || self.regs.rd(VF_MMU_INVALIDATE) & (1 << 31) == 0)
        {
            Ok(())
        } else {
            Err(ETIMEDOUT)
        }
    }

    /// TLB invalidate of `pdb` (0 = every PDB).
    #[inline(never)]
    pub fn tlb_invalidate(&self, pdb: u64) -> Result<(), i32> {
        let mut v = (1u32 << 31) | 1; // TRIGGER, ALL_VA
        self.invalidate_wait()?;
        if pdb != 0 {
            // PDB ADDR 31:4 = address >> 12, aperture 1:1 = video memory; upper bits 19:0
            self.regs
                .wr(VF_MMU_INVALIDATE_PDB, ((pdb >> 12) as u32) << 4);
            self.regs
                .wr(VF_MMU_INVALIDATE_UPDB, ((pdb >> 40) as u32) & 0xf_ffff);
        } else {
            v |= 1 << 1; // ALL_PDB
        }
        self.regs.wr(VF_MMU_INVALIDATE, v);
        self.invalidate_wait()
    }

    // ---- BAR1 ----

    /// Maps video memory 1:1 into BAR1 under GSP-RM's BAR1 root (2 MiB pages), then checks a word both ways. The
    /// extent is published (`bar1_mapped`) only once the invalidate and the check succeeded; on any failure the
    /// tables go back.
    #[inline(never)]
    pub fn bar1_identity(&mut self) -> Result<(), i32> {
        let (len, n_pd0) = fw::bar1_layout(self.bar1_size, self.info.fb_length).ok_or(EINVAL)?;
        let root = self.info.bar1_pde;
        if self.bar1_tables != 0
            || root & 7 != 0
            || root
                .checked_add(8)
                .is_none_or(|end| end > self.info.fb_length)
        {
            return Err(EINVAL);
        }
        // The middle levels cover at least 256 GiB. Only PD0 needs multiple pages.
        let upper_pages = self.format.dir_shifts().len() as u64 - 2;
        let bytes = (upper_pages + n_pd0 + u64::from(self.gb206_doorbell)) << 12;
        let base = self.alloc(bytes, 0x1000).ok_or(ENOMEM)?;
        self.format
            .write_bar1_tables(base, len, n_pd0, |p, e| self.wr64(p, e));
        let identity_len = if self.gb206_doorbell {
            let Some(remaining) =
                self.format
                    .write_gb206_bar1_doorbell(base, len, n_pd0, |p, e| self.wr64(p, e))
            else {
                self.free(base, bytes);
                return Err(EINVAL);
            };
            remaining
        } else {
            len
        };
        self.bar1_saved_entry = self.rd64(root);
        self.bar1_tables = base;
        self.bar1_tables_bytes = bytes;
        self.wr64(root, self.format.directory(base, true));
        let _ = self.rd64(root);
        if let Err(e) = self
            .tlb_invalidate(0)
            .and_then(|()| self.bar1_check(identity_len))
        {
            let _ = self.restore_bar1();
            return Err(e);
        }
        self.bar1_mapped = identity_len;
        crate::ga10x_gsp::note(
            self.regs.0,
            b"BAR1 identity (bytes, root, tables, table bytes)\0",
            identity_len,
            root,
            base,
            bytes,
        );
        Ok(())
    }

    pub(crate) fn usermode_bar1_base(&self) -> Option<u64> {
        (self.gb206_doorbell && self.bar1_mapped != 0).then_some(self.bar1_mapped)
    }

    pub(crate) fn read_fifo_progress(
        &self,
        field: fw::FifoProgressWord,
        base: u64,
        bytes: u64,
        record: u64,
    ) -> Option<u32> {
        let (page, offset) = field.bar1_word(base, bytes, record, self.bar1_mapped)?;
        let pci = self.regs.0;
        unsafe {
            if nv_rs_pci_bar1_map(pci, page, 0x1000) != 0 {
                return None;
            }
            let mut value = 0;
            let status = nv_rs_pci_bar1_read32(pci, offset, &mut value);
            nv_rs_pci_bar1_unmap(pci);
            (status == 0).then_some(value)
        }
    }

    fn restore_bar1(&mut self) -> Result<(), i32> {
        self.bar1_mapped = 0;
        self.wr64(self.info.bar1_pde, self.bar1_saved_entry);
        let _ = self.rd64(self.info.bar1_pde);
        // If a GPU can still see the old translation, reserve its pages until teardown.
        self.tlb_invalidate(0)?;
        self.free(self.bar1_tables, self.bar1_tables_bytes);
        self.bar1_tables = 0;
        Ok(())
    }

    /// Verify the same VRAM word through both BARs, preserving its contents.
    #[inline(never)]
    fn bar1_check(&self, mapped_bytes: u64) -> Result<(), i32> {
        let va = self.info.heap_base.checked_add(0xfff).ok_or(EINVAL)? & !0xfff;
        let end = va.checked_add(0x1000).ok_or(EINVAL)?;
        if end > mapped_bytes || end - 1 > self.client_last {
            return Err(ENOSPC);
        }
        let pci = self.regs.0;
        if unsafe { nv_rs_pci_bar1_map(pci, va, 0x1000) } != 0 {
            return Err(EIO);
        }
        let original = self.rd32(va);
        let test = !original;
        self.wr32(va, test);
        let _ = self.rd32(va);
        let mut got = 0;
        let matched = unsafe {
            nv_rs_pci_bar1_read32(pci, 0, &mut got) == 0
                && got == test
                && nv_rs_pci_bar1_write32(pci, 0, original) == 0
                && nv_rs_pci_bar1_read32(pci, 0, &mut got) == 0
                && got == original
        } && self.rd32(va) == original;
        unsafe { nv_rs_pci_bar1_unmap(pci) };
        self.wr32(va, original);
        let _ = self.rd32(va);
        if matched {
            Ok(())
        } else {
            Err(EIO)
        }
    }

    // ---- VA spaces the kernel side manages ----

    /// Build the directories covering GSP-RM's reserved range and describe them to COPY_SERVER_RESERVED_PDES.
    #[inline(never)]
    pub fn vas_server_pdes(&mut self, params: &mut [u8], pd: &mut [u64; 5]) -> Result<(), i32> {
        let shifts = self.format.dir_shifts();
        let va = SPLIT_VAS_START;
        if params.len() < 0xb8 {
            return Err(EINVAL);
        }
        for i in 0..shifts.len() {
            match self.alloc(0x1000, 0x1000) {
                Some(p) => pd[i] = p,
                None => {
                    for &p in &pd[..i] {
                        self.free(p, 0x1000);
                    }
                    return Err(ENOMEM);
                }
            }
        }
        fw::zero(&mut params[..0xb8]);
        let w = |p: &mut [u8], o: usize, v: u64| fw::wr64(p, o, v).map_err(|_| EINVAL);
        w(params, 0x08, 0x20_0000)?;
        w(params, 0x10, va)?;
        w(params, 0x18, va + SPLIT_VAS_SIZE - 1)?;
        fw::wr32(params, 0x20, shifts.len() as u32).map_err(|_| EINVAL)?;
        for (depth, &shift) in shifts.iter().enumerate() {
            if depth + 1 < shifts.len() {
                let slot = u64::from(self.format.dir_index(va, depth));
                self.wr64(
                    pd[depth] + 8 * slot,
                    self.format.directory(pd[depth + 1], true),
                );
            }
            let size = if depth == 0 {
                u64::from(self.format.root_entries()) * 8
            } else {
                0x1000
            };
            let l = 0x28 + 24 * depth;
            w(params, l, pd[depth])?;
            w(params, l + 8, size)?;
            fw::wr32(params, l + 16, 1).map_err(|_| EINVAL)?;
            fw::wr32(params, l + 20, shift).map_err(|_| EINVAL)?;
        }
        Ok(())
    }

    /// Map a page under a kernel-owned directory. Never descend through a large leaf or a sysmem PDE.
    #[inline(never)]
    pub fn map4k(&mut self, root: u64, va: u64, pa: u64, sys: bool) -> Result<(), i32> {
        let mut table = root;
        let dirs = self.format.dir_shifts().len();
        for depth in 0..dirs {
            let slot = u64::from(self.format.dir_index(va, depth));
            let double = depth + 1 == dirs;
            let mut pos = table + slot * if double { 16 } else { 8 };
            let mut e = self.rd64(pos);
            if e & 1 != 0 {
                return Err(EINVAL);
            }
            if double {
                pos += 8;
                e = self.rd64(pos);
            }
            table = if let Some(p) = self.format.video_child(e, false) {
                p
            } else if e & 7 == 0 {
                let child = self.alloc(0x1000, 0x1000).ok_or(ENOMEM)?;
                self.wr64(pos, self.format.directory(child, true));
                child
            } else {
                return Err(EINVAL);
            };
        }
        let aperture = if sys {
            Aperture::SystemCoherent
        } else {
            Aperture::Video
        };
        let pte = self
            .format
            .pte(pa, aperture, Protection::ReadWriteAtomic, !sys, 0)
            .ok_or(EINVAL)?;
        self.wr64(table + ((va >> 12) & 0x1ff) * 8, pte);
        Ok(())
    }
}

/// A heap buffer for one GSP-RM parameter block (kept off the stack).
pub(crate) fn params(len: usize) -> Result<Bytes, i32> {
    Bytes::zeroed(len.max(16))
}
