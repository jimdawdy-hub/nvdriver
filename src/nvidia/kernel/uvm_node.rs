//! Kernel FFI for `/dev/nvidia-rs-uvm` (`kernel-open/nvidia/uvm_node.c`),
//! wrapping `nv_rs_core::uvm::va_space::KernelFile` and a per-GPU sysmem
//! GPU page-table walker (`SysmemPageTree`).
use crate::kernel_vec::KernelVec;
use crate::rmapi_node;
use core::ffi::c_void;
use core::{mem, ptr, slice};
use nv_rs_abi::NvStatus;
use nv_rs_core::gpu::multi_gpu::PeerDmaWindow;
use nv_rs_core::uvm::gpu_ops::Unavailable;
use nv_rs_core::uvm::ioctl::{self, MappingAttributes};
use nv_rs_core::uvm::replayable_faults::{CoalescedFault, FaultMapResult, FaultPageMapper};
use nv_rs_core::uvm::status;
use nv_rs_core::uvm::va_space::{
    Backend, ChannelInfo, ChannelResource, Environment, GpuProperties, KernelFile, Protection,
    RmUserObject, Vma,
};
use nv_rs_core::uvm::{mmu_v2, mmu_v3::Aperture, page_table::PageTableFormat};

unsafe extern "C" {
    fn nv_rs_uvm_dev_get(gpu_id: u32) -> *mut c_void;
    fn nv_rs_uvm_peer_map(
        dev: *mut c_void,
        owner_gpu: u32,
        phys: u64,
        bytes: u64,
        dma: *mut u64,
        owner: *mut *mut c_void,
    ) -> i32;
    fn nv_rs_uvm_peer_unmap(dev: *mut c_void, owner: *mut c_void, dma: u64, bytes: u64);
    fn nv_rs_uvm_dev_put(dev_ptr: *mut c_void);
    fn nv_rs_uvm_alloc_pt_page_for_dev(
        dev_ptr: *mut c_void,
        dma_out: *mut u64,
        cpu_out: *mut *mut c_void,
    ) -> i32;
    fn nv_rs_uvm_free_pt_page_for_dev(dev_ptr: *mut c_void, cpu_ptr: *mut c_void, dma_addr: u64);
    fn nv_rs_uvm_alloc_pt_page(phys_out: *mut u64, cpu_out: *mut *mut c_void) -> i32;
    fn nv_rs_uvm_free_pt_page(cpu_ptr: *mut c_void);
    fn nv_rs_uvm_cpu_to_dma(gpu_id: u32, cpu_ptr: *mut c_void) -> u64;
    fn nv_rs_uvm_fault_poll_start();
    fn nv_rs_uvm_link_pt(parent: *mut c_void, offset: u32, pde: u64, dual: bool);
    fn nv_rs_uvm_write64(cpu_ptr: *mut c_void, offset: u32, val: u64);
    fn nv_rs_uvm_write32(cpu_ptr: *mut c_void, offset: u32, val: u32);
    fn nv_rs_uvm_insert_page(vma: *mut c_void, addr: u64, cpu_ptr: *mut c_void) -> i32;
    fn nv_rs_uvm_kvzalloc(size: usize) -> *mut c_void;
    fn nv_rs_uvm_kvfree(ptr: *mut c_void);
    fn nv_rs_rmapi_os_page_dma(gpu_id: u32, token: u64, page_index: u64, dma_out: *mut u64) -> u32;
}

const MAX_RANGES: usize = 4096;
const MAX_CHANNELS: usize = 1024;
const MAX_MANAGED_BYTES: u64 = 256 * 1024 * 1024;
const PAGE_4K: u64 = mmu_v2::PAGE_4K;
const PAGE_2M: u64 = mmu_v2::PAGE_2M;

#[derive(Clone, Copy, PartialEq, Eq)]
enum HugeMapResult {
    Mapped,
    HasSubtable,
    NoMemory,
}

pub type UvmFile = KernelFile<MAX_RANGES, MAX_CHANNELS>;

static EMPTY: UvmFile = UvmFile::new();

const EINVAL: i32 = -22;
const ENOSYS: i32 = -38;
const EOPNOTSUPP: i32 = -95;

#[derive(Clone, Copy)]
struct PtPage {
    phys: u64,
    cpu: *mut c_void,
    /// Parent table index and slot (for quick child lookup without reading back).
    parent: u32,
    slot: u16,
    _level: u8,
}

#[derive(Clone, Copy)]
struct PeerMapping {
    owner_gpu: u32,
    owner_dev: *mut c_void,
    va: u64,
    window: PeerDmaWindow,
}

/// DMA-coherent page tables owned by one GPU VA space.
struct SysmemPageTree {
    format: PageTableFormat,
    active: bool,
    globals_mapped: bool,
    token: u64,
    owner: usize,
    gpu_id: u32,
    dev: *mut c_void,
    root_phys: u64,
    pages: KernelVec<PtPage>,
    peer_mappings: KernelVec<Option<PeerMapping>>,
    /// Last child found under a parent of each level. A hint only: `find_child`
    /// re-checks index, parent and slot, so a stale entry (after `clear_and_free`)
    /// just misses. Without it every PTE write scanned the whole page list four
    /// times, quadratic in the mapping size (a 72 GiB cudaHostRegister held the UVM
    /// lock for tens of minutes).
    last_child: core::cell::Cell<[u32; 5]>,
}

impl SysmemPageTree {
    const fn new() -> Self {
        Self {
            format: PageTableFormat::V2,
            active: false,
            globals_mapped: false,
            token: 0,
            owner: 0,
            gpu_id: 0,
            dev: ptr::null_mut(),
            root_phys: 0,
            pages: KernelVec::new(),
            peer_mappings: KernelVec::new(),
            last_child: core::cell::Cell::new([0; 5]),
        }
    }

    fn alloc_page(&mut self, parent: u32, slot: u16, level: u8) -> Option<usize> {
        let mut phys = 0u64;
        let mut cpu: *mut c_void = ptr::null_mut();
        if unsafe { nv_rs_uvm_alloc_pt_page_for_dev(self.dev, &mut phys, &mut cpu) } != 0 {
            return None;
        }
        let Some(idx) = self.pages.push(PtPage {
            phys,
            cpu,
            parent,
            slot,
            _level: level,
        }) else {
            unsafe { nv_rs_uvm_free_pt_page_for_dev(self.dev, cpu, phys) };
            return None;
        };
        Some(idx)
    }

    fn init(&mut self, token: u64, gpu_id: u32) -> bool {
        if self.active && self.token == token {
            return true;
        }
        #[cfg(not(nv_rs_edu_guest))]
        {
            self.format = crate::ga10x::get(gpu_id).map_or(PageTableFormat::V2, |g| g.mem.format);
        }
        self.dev = unsafe { nv_rs_uvm_dev_get(gpu_id) };
        if let Some(root) = self.alloc_page(u32::MAX, 0, 0) {
            self.token = token;
            self.owner = unsafe { *ptr::addr_of!(CURRENT_UVM_FILE) };
            self.gpu_id = gpu_id;
            self.root_phys = self.pages.as_slice()[root].phys;
            self.active = true;
            true
        } else {
            if !self.dev.is_null() {
                unsafe { nv_rs_uvm_dev_put(self.dev) };
                self.dev = ptr::null_mut();
            }
            false
        }
    }

    fn destroy(&mut self) {
        let dev = self.dev;
        for page in self.pages.iter() {
            if !page.cpu.is_null() {
                unsafe { nv_rs_uvm_free_pt_page_for_dev(dev, page.cpu, page.phys) };
            }
        }
        self.pages.clear_and_free();
        self.release_peer_mappings(0, u64::MAX);
        self.peer_mappings.clear_and_free();
        if !dev.is_null() {
            unsafe { nv_rs_uvm_dev_put(dev) };
            self.dev = ptr::null_mut();
        }
        self.token = 0;
        self.gpu_id = 0;
        self.root_phys = 0;
        self.active = false;
        self.globals_mapped = false;
    }

    #[cfg(not(nv_rs_edu_guest))]
    fn peer_dma(&mut self, owner_gpu: u32, va: u64, resource: u64, bytes: u64) -> Option<u64> {
        for mapping in self.peer_mappings.iter().flatten() {
            if mapping.owner_gpu == owner_gpu
                && va.checked_sub(mapping.va) == resource.checked_sub(mapping.window.bar_phys)
            {
                if let Some(dma) = mapping.window.address(resource, bytes) {
                    return Some(dma);
                }
            }
        }
        let vacant = self.peer_mappings.iter().position(Option::is_none);
        if vacant.is_none() && !self.peer_mappings.reserve_one() {
            return None;
        }
        let (mut dma, mut owner_dev) = (0, ptr::null_mut());
        if unsafe {
            nv_rs_uvm_peer_map(
                self.dev,
                owner_gpu,
                resource,
                bytes,
                &mut dma,
                &mut owner_dev,
            )
        } != 0
        {
            return None;
        }
        let window = PeerDmaWindow {
            bar_phys: resource,
            dma,
            bytes,
        };
        let mapping = PeerMapping {
            owner_gpu,
            owner_dev,
            va,
            window,
        };
        if let Some(i) = vacant {
            self.peer_mappings.as_mut_slice()[i] = Some(mapping);
        } else if self.peer_mappings.push(Some(mapping)).is_none() {
            unsafe { nv_rs_uvm_peer_unmap(self.dev, owner_dev, dma, bytes) };
            return None;
        }
        window.address(resource, bytes)
    }

    /// Call only after the hardware discarded these VA translations or the root was detached.
    fn release_peer_mappings(&mut self, base: u64, len: u64) {
        for slot in self.peer_mappings.iter_mut() {
            let Some(mapping) = *slot else {
                continue;
            };
            if mapping
                .va
                .checked_sub(base)
                .and_then(|offset| offset.checked_add(mapping.window.bytes))
                .is_some_and(|end| end <= len)
            {
                unsafe {
                    nv_rs_uvm_peer_unmap(
                        self.dev,
                        mapping.owner_dev,
                        mapping.window.dma,
                        mapping.window.bytes,
                    )
                };
                *slot = None;
            }
        }
    }

    fn flush(&self) -> bool {
        #[cfg(not(nv_rs_edu_guest))]
        if let Some(done) = crate::gsp_route::ga10x_flush(self.gpu_id) {
            return done;
        }
        unsafe { rmapi_node::flush_gpu_tlb(self.gpu_id, self.root_phys) };
        true
    }

    fn find_child(&self, parent: usize, slot: u16) -> Option<usize> {
        let slice = self.pages.as_slice();
        let is_child = |i: usize| {
            i > 0 && i < slice.len() && slice[i].parent == parent as u32 && slice[i].slot == slot
        };
        let level = slice
            .get(parent)
            .map_or(0, |p| usize::from(p._level))
            .min(4);
        let mut last = self.last_child.get();
        let hint = last[level] as usize;
        // Sequential VAs: the same child again, or the one allocated right after it.
        let found = if is_child(hint) {
            Some(hint)
        } else if is_child(hint + 1) {
            Some(hint + 1)
        } else {
            (1..slice.len()).find(|&i| is_child(i))
        };
        if let Some(i) = found {
            last[level] = i as u32;
            self.last_child.set(last);
        }
        found
    }

    fn find_or_alloc_child(&mut self, parent: usize, slot: u16, level: u8) -> Option<usize> {
        if let Some(i) = self.find_child(parent, slot) {
            return Some(i);
        }
        let parent_cpu = self.pages.as_slice()[parent].cpu;
        let dual = usize::from(level) == self.format.dir_shifts().len();
        let offset = u32::from(slot) * if dual { 16 } else { 8 };
        let old = if dual {
            unsafe {
                parent_cpu
                    .byte_add(offset as usize)
                    .cast::<u64>()
                    .read_volatile()
            }
        } else {
            0
        };
        if old & 1 != 0 && self.format.split_2m_pte(old, 0).is_none() {
            return None;
        }
        let child = self.alloc_page(parent as u32, slot, level)?;
        let page = self.pages.as_slice()[child];
        if old & 1 != 0 {
            for i in 0..512u16 {
                if let Some(leaf) = self.format.split_2m_pte(old, i) {
                    unsafe { nv_rs_uvm_write64(page.cpu, u32::from(i) * 8, leaf) };
                }
            }
        }
        let mut last = self.last_child.get();
        last[usize::from(level.saturating_sub(1)).min(4)] = child as u32;
        self.last_child.set(last);
        unsafe {
            nv_rs_uvm_link_pt(
                parent_cpu,
                offset,
                self.format.directory(page.phys, false),
                dual,
            )
        };
        Some(child)
    }

    fn ensure_table(&mut self, va: u64, depth: usize) -> Option<usize> {
        let mut table = 0;
        for i in 0..depth {
            table = self.find_or_alloc_child(table, self.format.dir_index(va, i), (i + 1) as u8)?;
        }
        Some(table)
    }

    fn existing_table(&self, va: u64, depth: usize) -> Option<usize> {
        let mut table = 0;
        for i in 0..depth {
            table = self.find_child(table, self.format.dir_index(va, i))?;
        }
        Some(table)
    }

    fn pte(
        &self,
        phys: u64,
        aperture: Aperture,
        prot: Protection,
        cached: bool,
        kind: u64,
    ) -> Option<u64> {
        let pte = self.format.pte(phys, aperture, prot, cached, kind)?;
        #[cfg(not(nv_rs_edu_guest))]
        if self.format == PageTableFormat::V2 {
            return Some(crate::gsp_route::ga10x_kind(self.gpu_id, pte));
        }
        Some(pte)
    }

    fn write_pte_2m(&mut self, va: u64, pte: u64) -> HugeMapResult {
        if !self.active {
            return HugeMapResult::NoMemory;
        }
        let depth = self.format.dir_shifts().len() - 1;
        let i0 = self.format.dir_index(va, depth);
        let Some(p0) = self.ensure_table(va, depth) else {
            return HugeMapResult::NoMemory;
        };
        if self.find_child(p0, i0).is_some() {
            return HugeMapResult::HasSubtable;
        }
        let slot_off = u32::from(i0) * 16;
        let p0_cpu = self.pages.as_slice()[p0].cpu;
        unsafe {
            nv_rs_uvm_write64(p0_cpu, slot_off, pte);
            nv_rs_uvm_write64(p0_cpu, slot_off + 8, 0);
        }
        HugeMapResult::Mapped
    }

    fn write_pte_4k(&mut self, va: u64, pte: u64) -> bool {
        if !self.active {
            return false;
        }
        let ip = ((va >> 12) & 0x1ff) as u16;
        let Some(pt) = self.ensure_table(va, self.format.dir_shifts().len()) else {
            return false;
        };
        let pt_cpu = self.pages.as_slice()[pt].cpu;
        unsafe { nv_rs_uvm_write64(pt_cpu, u32::from(ip) * 8, pte) };
        true
    }

    fn map_page_4k_kind(
        &mut self,
        va: u64,
        phys: u64,
        is_video: bool,
        prot: Protection,
        cached: bool,
        kind: u64,
    ) -> bool {
        let aperture = if is_video {
            Aperture::Video
        } else {
            Aperture::SystemCoherent
        };
        self.pte(phys, aperture, prot, cached, kind)
            .is_some_and(|pte| self.write_pte_4k(va, pte))
    }

    fn map_uvm_sysmem_4k(&mut self, va: u64, dma: u64, prot: Protection, cached: bool) -> bool {
        self.write_pte_4k(va, self.format.uvm_sysmem_pte(dma, prot, cached))
    }

    fn map_sked_reflected_4k(&mut self, va: u64) -> bool {
        let pte = self.format.sked_pte();
        #[cfg(not(nv_rs_edu_guest))]
        let pte = if self.format == PageTableFormat::V2 {
            crate::gsp_route::ga10x_kind(self.gpu_id, pte)
        } else {
            pte
        };
        self.write_pte_4k(va, pte)
    }

    fn unmap_page_4k(&self, va: u64) {
        if !self.active {
            return;
        }
        if let Some(pt) = self.existing_table(va, self.format.dir_shifts().len()) {
            let off = ((va >> 12) & 0x1ff) as u32 * 8;
            unsafe { nv_rs_uvm_write64(self.pages.as_slice()[pt].cpu, off, 0) };
        }
    }

    /// Split a large mapping at a subrange boundary before changing any translations.
    fn prepare_partial_unmap(&mut self, va: u64) -> bool {
        let dirs = self.format.dir_shifts().len();
        let Some(parent) = self.existing_table(va, dirs - 1) else {
            return true;
        };
        let slot = self.format.dir_index(va, dirs - 1);
        if self.find_child(parent, slot).is_some() {
            return true;
        }
        let cpu = self.pages.as_slice()[parent].cpu;
        let entry = unsafe {
            cpu.byte_add(usize::from(slot) * 16)
                .cast::<u64>()
                .read_volatile()
        };
        entry & 1 == 0 || self.find_or_alloc_child(parent, slot, dirs as u8).is_some()
    }

    fn unmap_range(&mut self, base: u64, length: u64) -> bool {
        if !self.active || length == 0 {
            return true;
        }
        let Some(end) = base.checked_add(length) else {
            return false;
        };
        if (base & (PAGE_2M - 1) != 0 && !self.prepare_partial_unmap(base))
            || (end & (PAGE_2M - 1) != 0 && !self.prepare_partial_unmap(end - 1))
        {
            return false;
        }
        let slice = self.pages.as_slice();
        let mut cur = 0u64;
        while cur < length {
            let va = base + cur;
            if (va & (PAGE_2M - 1)) == 0 && (length - cur) >= PAGE_2M {
                let depth = self.format.dir_shifts().len() - 1;
                let i0 = self.format.dir_index(va, depth);
                if let Some(p0) = self.existing_table(va, depth) {
                    if let Some(pt) = self.find_child(p0, i0) {
                        for ip in 0..512u32 {
                            unsafe { nv_rs_uvm_write64(slice[pt].cpu, ip * 8, 0) };
                        }
                    } else {
                        let off = u32::from(i0) * 16;
                        unsafe {
                            nv_rs_uvm_write64(slice[p0].cpu, off, 0);
                            nv_rs_uvm_write64(slice[p0].cpu, off + 8, 0);
                        }
                    }
                }
                cur += PAGE_2M;
            } else {
                self.unmap_page_4k(va);
                cur += PAGE_4K;
            }
        }
        true
    }
}

static mut PAGE_TREES: KernelVec<SysmemPageTree> = KernelVec::new();

fn find_tree_mut(token: u64) -> Option<&'static mut SysmemPageTree> {
    let trees = unsafe { &mut *ptr::addr_of_mut!(PAGE_TREES) };
    trees.iter_mut().find(|t| t.active && t.token == token)
}

fn find_tree(token: u64) -> Option<&'static SysmemPageTree> {
    let trees = unsafe { &*ptr::addr_of!(PAGE_TREES) };
    trees.iter().find(|t| t.active && t.token == token)
}

fn find_tree_by_client_and_gpu_mut(
    client: u32,
    gpu_id: u32,
) -> Option<&'static mut SysmemPageTree> {
    let trees = unsafe { &mut *ptr::addr_of_mut!(PAGE_TREES) };
    if let Some(pos) = trees
        .iter()
        .position(|t| t.active && (t.token >> 32) as u32 == client && t.gpu_id == gpu_id)
    {
        return Some(&mut trees.as_mut_slice()[pos]);
    }
    trees
        .iter_mut()
        .find(|t| t.active && (t.token >> 32) as u32 == client)
}

/// UVM peer mapping into a GA10x pair's BAR1 window: system-memory-aperture PTEs to the owner's BAR1 bus address,
/// uncached, without atomics (PCIe), pitch kind; 2 MiB PTEs where the VA, the bus address and the length allow (as
/// nvdriver's own video-memory path and NVIDIA's UVM for external memory), 4 KiB at the edges. With 4 KiB tables for
/// 20 GiB of peer memory the V100's stores into it ran at a quarter of the speed.
#[cfg(not(nv_rs_edu_guest))]
#[inline(never)]
fn map_peer_bar1(
    tree: &mut SysmemPageTree,
    base: u64,
    bus: u64,
    length: u64,
    attributes: &MappingAttributes,
) -> NvStatus {
    let (p, _) =
        mmu_v2::decode_external_attrs(attributes.mapping_type, attributes.caching_type, false);
    let p = if matches!(p, Protection::ReadWriteAtomic) {
        Protection::ReadWrite
    } else {
        p
    };
    let mut cur = 0u64;
    while cur < length {
        if (base + cur) & (PAGE_2M - 1) == 0
            && (bus + cur) & (PAGE_2M - 1) == 0
            && length - cur >= PAGE_2M
        {
            let Some(pte) = tree.pte(
                bus + cur,
                Aperture::SystemCoherent,
                p,
                false,
                mmu_v2::PTE_KIND_PITCH,
            ) else {
                return status::INVALID_ARGUMENT;
            };
            match tree.write_pte_2m(base + cur, pte) {
                HugeMapResult::Mapped => {
                    cur += PAGE_2M;
                    continue;
                }
                HugeMapResult::NoMemory => return status::NO_MEMORY,
                HugeMapResult::HasSubtable => {}
            }
        }
        if !tree.map_page_4k_kind(
            base + cur,
            bus + cur,
            false,
            p,
            false,
            mmu_v2::PTE_KIND_PITCH,
        ) {
            return status::NO_MEMORY;
        }
        cur += PAGE_4K;
    }
    status::OK
}

/// Maps all 4 KiB pages of the 3 global GR circular buffers into `tree`.
/// On OOM, unmaps every page mapped during this attempt and returns `false` so
/// the caller can fail the bind while leaving `tree.globals_mapped = false` for retry.
#[inline(never)]
fn map_global_ctx_buffers(tree: &mut SysmemPageTree, globals: &[(u64, u64, u64); 3]) -> bool {
    for (buf_idx, &(va, phys, size)) in globals.iter().enumerate() {
        if va != 0 && phys != 0 && size != 0 {
            let pages = size / PAGE_4K;
            for i in 0..pages {
                if !tree.map_page_4k_kind(
                    va + i * PAGE_4K,
                    phys + i * PAGE_4K,
                    true,
                    Protection::ReadWriteAtomic,
                    true,
                    mmu_v2::PTE_KIND_PITCH,
                ) {
                    for j in 0..i {
                        tree.unmap_page_4k(va + j * PAGE_4K);
                    }
                    for &(prev_va, prev_phys, prev_size) in &globals[..buf_idx] {
                        if prev_va != 0 && prev_phys != 0 && prev_size != 0 {
                            for j in 0..(prev_size / PAGE_4K) {
                                tree.unmap_page_4k(prev_va + j * PAGE_4K);
                            }
                        }
                    }
                    return false;
                }
            }
        }
    }
    true
}

fn alloc_tree(token: u64, gpu_id: u32) -> Option<&'static mut SysmemPageTree> {
    let trees = unsafe { &mut *ptr::addr_of_mut!(PAGE_TREES) };
    if let Some(pos) = trees.iter().position(|t| t.active && t.token == token) {
        return Some(&mut trees.as_mut_slice()[pos]);
    }
    let pos = if let Some(pos) = trees.iter().position(|t| !t.active) {
        pos
    } else {
        trees.push(SysmemPageTree::new())?
    };
    let slice = trees.as_mut_slice();
    if slice[pos].init(token, gpu_id) {
        Some(&mut slice[pos])
    } else {
        None
    }
}

#[derive(Clone, Copy)]
struct SemPool {
    active: bool,
    owner: usize,
    base: u64,
    length: u64,
}

impl SemPool {
    const fn empty() -> Self {
        Self {
            active: false,
            owner: 0,
            base: 0,
            length: 0,
        }
    }
}

#[derive(Clone, Copy)]
struct SemPage {
    cpu: *mut c_void,
    pool: u32,
    index: u32,
}

impl SemPage {
    const fn empty() -> Self {
        Self {
            cpu: ptr::null_mut(),
            pool: u32::MAX,
            index: 0,
        }
    }
}

struct SemaphorePoolTable {
    pools: KernelVec<SemPool>,
    pages: KernelVec<SemPage>,
}

impl SemaphorePoolTable {
    const fn new() -> Self {
        Self {
            pools: KernelVec::new(),
            pages: KernelVec::new(),
        }
    }

    fn find_pool(&self, owner: usize, base: u64) -> Option<usize> {
        self.pools
            .iter()
            .position(|p| p.active && p.owner == owner && p.base == base)
    }

    fn alloc(&mut self, owner: usize, base: u64, length: u64) -> NvStatus {
        let count = (length / PAGE_4K) as usize;
        if count == 0 || count > u32::MAX as usize {
            return status::INVALID_ARGUMENT;
        }
        let pool_idx = if let Some(idx) = self.pools.iter().position(|p| !p.active) {
            idx
        } else {
            let Some(idx) = self.pools.push(SemPool::empty()) else {
                return status::NO_MEMORY;
            };
            idx
        };
        let pool_id = pool_idx as u32;
        let mut search = 0usize;
        for allocated in 0..count {
            let mut _phys = 0u64;
            let mut cpu: *mut c_void = ptr::null_mut();
            if unsafe { nv_rs_uvm_alloc_pt_page(&mut _phys, &mut cpu) } != 0 {
                self.free_pool_pages(pool_id);
                return status::NO_MEMORY;
            }
            let entry = SemPage {
                cpu,
                pool: pool_id,
                index: allocated as u32,
            };
            let existing_len = self.pages.len();
            let mut placed = false;
            if search < existing_len {
                let slice = self.pages.as_mut_slice();
                while search < existing_len {
                    if slice[search].pool == u32::MAX {
                        slice[search] = entry;
                        search += 1;
                        placed = true;
                        break;
                    }
                    search += 1;
                }
            }
            if !placed {
                if self.pages.push(entry).is_none() {
                    unsafe { nv_rs_uvm_free_pt_page(cpu) };
                    self.free_pool_pages(pool_id);
                    return status::NO_MEMORY;
                }
                search = self.pages.len();
            }
        }
        self.pools.as_mut_slice()[pool_idx] = SemPool {
            active: true,
            owner,
            base,
            length,
        };
        status::OK
    }

    fn free_pool_pages(&mut self, pool_idx: u32) {
        for slot in self.pages.iter_mut() {
            if slot.pool == pool_idx {
                if !slot.cpu.is_null() {
                    unsafe { nv_rs_uvm_free_pt_page(slot.cpu) };
                }
                *slot = SemPage::empty();
            }
        }
    }

    fn free(&mut self, owner: usize, base: u64) {
        if let Some(pool_idx) = self.find_pool(owner, base) {
            self.free_pool_pages(pool_idx as u32);
            self.pools.as_mut_slice()[pool_idx] = SemPool::empty();
        }
    }

    fn free_all_for_owner(&mut self, owner: usize) {
        for pool_idx in 0..self.pools.len() {
            if self.pools.as_slice()[pool_idx].active
                && self.pools.as_slice()[pool_idx].owner == owner
            {
                self.free_pool_pages(pool_idx as u32);
                self.pools.as_mut_slice()[pool_idx] = SemPool::empty();
            }
        }
    }

    fn destroy_all(&mut self) {
        for slot in self.pages.iter() {
            if !slot.cpu.is_null() {
                unsafe { nv_rs_uvm_free_pt_page(slot.cpu) };
            }
        }
        self.pages.clear_and_free();
        self.pools.clear_and_free();
    }
}

static mut SEM_POOLS: SemaphorePoolTable = SemaphorePoolTable::new();
static mut CURRENT_MMAP_VMA: *mut c_void = ptr::null_mut();
static mut CURRENT_UVM_FILE: usize = 0;

fn valid(file: *mut UvmFile) -> bool {
    !file.is_null() && (file as usize).is_multiple_of(mem::align_of::<UvmFile>())
}

/// Kernel UVM backend bridging `va_space::KernelFile` to the 5-level GV100 sysmem page tree
/// and the RM API node.
struct KernelUvmBackend;

impl Backend for KernelUvmBackend {
    fn peer_access_supported(&self, gpu_a: u8, gpu_b: u8) -> bool {
        match unsafe {
            (
                rmapi_node::gpu_id_of_minor(gpu_a),
                rmapi_node::gpu_id_of_minor(gpu_b),
            )
        } {
            (Some(local), Some(remote)) => !rmapi_node::pcie_peer_denied(local, remote),
            _ => false,
        }
    }

    fn retain_gpu(
        &mut self,
        uuid: &[u8; 16],
        _rm: &RmUserObject,
    ) -> Result<Result<GpuProperties, NvStatus>, Unavailable> {
        let Some((minor, _gpu_id)) = (unsafe { rmapi_node::lookup_gpu_by_uuid(uuid) }) else {
            return Ok(Err(status::GPU_UUID_NOT_FOUND));
        };
        #[cfg(not(nv_rs_edu_guest))]
        if let Some(g) = crate::ga10x::get(_gpu_id) {
            if g.boot_id().arch_family() == Some(nv_rs_core::gpu::chip_arch::ArchFamily::Blackwell2)
            {
                return Ok(Ok(GpuProperties::gb20x(minor, *uuid)));
            }
        }
        Ok(Ok(GpuProperties::volta(minor, *uuid)))
    }

    fn release_gpu(&mut self, _gpu: u8) -> Result<(), Unavailable> {
        Ok(())
    }

    fn create_gpu_va_space(
        &mut self,
        gpu: u8,
        rm: &RmUserObject,
    ) -> Result<Result<u64, NvStatus>, Unavailable> {
        let token = (u64::from(rm.client) << 32) | u64::from(rm.object);
        let gpu_id = unsafe { rmapi_node::gpu_id_of_minor(gpu) }.unwrap_or(0);
        if alloc_tree(token, gpu_id).is_none() {
            return Ok(Err(status::NO_MEMORY));
        }
        Ok(Ok(token))
    }

    fn set_page_directory(&mut self, gpu_va_space: u64) -> Result<NvStatus, Unavailable> {
        let Some(tree) = find_tree(gpu_va_space) else {
            return Ok(status::INVALID_STATE);
        };
        if tree.root_phys == 0 {
            return Ok(status::INVALID_STATE);
        }
        let client = (gpu_va_space >> 32) as u32;
        let handle = gpu_va_space as u32;
        Ok(unsafe {
            rmapi_node::set_vaspace_page_directory_full(
                client,
                handle,
                Some(tree.root_phys),
                u32::from(tree.format.root_entries()),
                true,
            )
        })
    }

    fn destroy_gpu_va_space(&mut self, gpu_va_space: u64) -> Result<(), Unavailable> {
        let client = (gpu_va_space >> 32) as u32;
        let handle = gpu_va_space as u32;
        let _st = unsafe { rmapi_node::set_vaspace_page_directory(client, handle, None) };
        // GA10x: when GSP-RM refused the UNSET, its channels may still walk the tree: it is kept (a leak, not a reuse)
        #[cfg(not(nv_rs_edu_guest))]
        if _st != status::OK
            && find_tree(gpu_va_space).is_some_and(|t| crate::gsp_route::ga10x_gpu(t.gpu_id))
        {
            return Ok(());
        }
        if let Some(tree) = find_tree_mut(gpu_va_space) {
            tree.destroy();
        }
        Ok(())
    }

    fn map_external(
        &mut self,
        gpu_va_space: u64,
        memory: &RmUserObject,
        base: u64,
        length: u64,
        offset: u64,
        attributes: &MappingAttributes,
    ) -> Result<NvStatus, Unavailable> {
        let Some((is_video, mem_gpu_id, token_or_vram, size, obj_pte_kind)) =
            (unsafe { rmapi_node::lookup_memory(memory.client, memory.object) })
        else {
            return Ok(status::INVALID_ARGUMENT);
        };
        if offset.checked_add(length).is_none_or(|end| end > size) {
            return Ok(status::INVALID_ARGUMENT);
        }
        let Some(tree) = find_tree_mut(gpu_va_space) else {
            return Ok(status::INVALID_STATE);
        };
        let is_peer_vram = is_video && tree.gpu_id != 0 && mem_gpu_id != tree.gpu_id;
        if is_peer_vram && rmapi_node::pcie_peer_denied(tree.gpu_id, mem_gpu_id) {
            return Ok(status::NOT_SUPPORTED);
        }
        let pte_is_video = is_video && !is_peer_vram;
        let (mut prot, mut cached) = mmu_v2::decode_external_attrs(
            attributes.mapping_type,
            attributes.caching_type,
            pte_is_video,
        );
        if is_peer_vram {
            // Peer VRAM (`NV_MMU_VER2_PTE_APERTURE_PEER_MEMORY`): uncached in local L2 (`VOL=1`).
            // Preserve `ReadWriteAtomic` (`ATOMIC_DISABLE=0`) over NVLink 2.0 peers (`uvm_volta_mmu.c:178-251`),
            // and downgrade to `ReadWrite` (`ATOMIC_DISABLE=1`) only for PCIe P2P peers.
            cached = false;
            let has_nvlink = unsafe {
                rmapi_node::nvlink_link_count(tree.gpu_id, mem_gpu_id) > 0
                    && rmapi_node::nvlink_link_count(mem_gpu_id, tree.gpu_id) > 0
            };
            prot = mmu_v2::peer_protection(prot, has_nvlink);
        }
        let kind = if is_peer_vram {
            mmu_v2::PTE_KIND_PITCH
        } else if attributes.format_type == 1 {
            mmu_v2::PTE_KIND_GENERIC_16BX2
        } else {
            u64::from(obj_pte_kind)
        };
        if is_video {
            if base.checked_add(length).is_none()
                || (base & (PAGE_4K - 1)) != 0
                || (offset & (PAGE_4K - 1)) != 0
                || (length & (PAGE_4K - 1)) != 0
            {
                return Ok(status::INVALID_ARGUMENT);
            }
            let mut peer_id: Option<u8> = None;
            // Preflight all segments before writing any PTE: reject unaligned segments and
            // resolve non-BAR1 peer-ID eligibility up front so a failing later segment cannot
            // leave an earlier BAR1/P2P prefix mapped on this GPU.
            let preflight = unsafe {
                rmapi_node::visit_video_range(
                    memory.client,
                    memory.object,
                    offset,
                    length,
                    |cur, seg_phys, seg_len| {
                        if (cur & (PAGE_4K - 1)) != 0
                            || (seg_phys & (PAGE_4K - 1)) != 0
                            || (seg_len & (PAGE_4K - 1)) != 0
                        {
                            return Err(status::INVALID_ARGUMENT);
                        }
                        if is_peer_vram {
                            #[cfg(not(nv_rs_edu_guest))]
                            if crate::gsp_route::ga10x_peer_bar1(
                                tree.gpu_id,
                                mem_gpu_id,
                                seg_phys,
                                seg_len,
                            )
                            .is_some()
                            {
                                return Ok(());
                            }
                            #[cfg(not(nv_rs_edu_guest))]
                            if tree.format == PageTableFormat::V3
                                || crate::ga10x::get(mem_gpu_id)
                                    .is_some_and(|gpu| gpu.mem.format == PageTableFormat::V3)
                            {
                                return Err(status::NOT_SUPPORTED);
                            }
                            if peer_id.is_none() {
                                let Some(pid) =
                                    rmapi_node::ensure_p2p_peer_id(tree.gpu_id, mem_gpu_id)
                                else {
                                    return Err(status::INVALID_STATE);
                                };
                                peer_id = Some(pid);
                            }
                        }
                        Ok(())
                    },
                )
            };
            if let Err(st) = preflight {
                return Ok(st);
            }
            let mut mapped_bytes = 0u64;
            let map_res = unsafe {
                rmapi_node::visit_video_range(
                    memory.client,
                    memory.object,
                    offset,
                    length,
                    |cur, seg_phys, seg_len| {
                        // a peer pair with a GA10x GPU: the owner's video memory through its BAR1 window,
                        // system-memory PTEs (uncached, no atomics, pitch): a PCIe write to the peer's BAR; no mailbox
                        #[cfg(not(nv_rs_edu_guest))]
                        if is_peer_vram {
                            if let Some(resource) = crate::gsp_route::ga10x_peer_bar1(
                                tree.gpu_id,
                                mem_gpu_id,
                                seg_phys,
                                seg_len,
                            ) {
                                let va = base + cur;
                                let dma = tree.peer_dma(mem_gpu_id, va, resource, seg_len)
                                    .ok_or(status::NOT_SUPPORTED)?;
                                // A failed BAR mapping can already have installed part of this segment.
                                mapped_bytes = cur + seg_len;
                                let st = map_peer_bar1(tree, va, dma, seg_len, attributes);
                                return if st == status::OK { Ok(()) } else { Err(st) };
                            }
                        }
                        let aperture = if is_peer_vram {
                            Aperture::Peer(peer_id.ok_or(status::INVALID_STATE)?)
                        } else {
                            Aperture::Video
                        };
                        let mut seg_off = 0u64;
                        while seg_off < seg_len {
                            let va = base + cur + seg_off;
                            let phys = seg_phys + seg_off;
                            if (va & (PAGE_2M - 1)) == 0
                                && (phys & (PAGE_2M - 1)) == 0
                                && (seg_len - seg_off) >= PAGE_2M
                            {
                                let pte = tree.pte(phys, aperture, prot, cached, kind)
                                    .ok_or(status::INVALID_ARGUMENT)?;
                                match tree.write_pte_2m(va, pte) {
                                    HugeMapResult::Mapped => {
                                        seg_off += PAGE_2M;
                                        mapped_bytes = mapped_bytes.saturating_add(PAGE_2M);
                                        continue;
                                    }
                                    HugeMapResult::NoMemory => return Err(status::NO_MEMORY),
                                    HugeMapResult::HasSubtable => {}
                                }
                            }
                            let pte = tree.pte(phys, aperture, prot, cached, kind)
                                .ok_or(status::INVALID_ARGUMENT)?;
                            if !tree.write_pte_4k(va, pte) {
                                return Err(status::NO_MEMORY);
                            }
                            seg_off += PAGE_4K;
                            mapped_bytes = mapped_bytes.saturating_add(PAGE_4K);
                        }
                        Ok(())
                    },
                )
            };
            if let Err(st) = map_res {
                if mapped_bytes > 0 {
                    if !tree.unmap_range(base, mapped_bytes) {
                        return Ok(status::NO_MEMORY);
                    }
                    if !tree.flush() {
                        return Ok(status::INVALID_STATE);
                    }
                    #[cfg(not(nv_rs_edu_guest))]
                    tree.release_peer_mappings(base, mapped_bytes);
                }
                return Ok(st);
            }
            return Ok(if tree.flush() { status::OK } else { status::INVALID_STATE });
        }
        let start_page = offset / PAGE_4K;
        let mut cur = 0u64;
        while cur < length {
            let va = base + cur;
            let page_idx = cur / PAGE_4K;
            let mut p = 0u64;
            if unsafe {
                nv_rs_rmapi_os_page_dma(
                    tree.gpu_id,
                    token_or_vram,
                    start_page + page_idx,
                    &mut p,
                )
            } != 0
            {
                return Ok(status::INVALID_ARGUMENT);
            }
            if !tree.map_page_4k_kind(va, p, false, prot, cached, kind) {
                return Ok(status::NO_MEMORY);
            }
            cur += PAGE_4K;
        }
        unsafe { rmapi_node::flush_gpu_tlb(tree.gpu_id, tree.root_phys) };
        Ok(status::OK)
    }

    fn unmap_external(
        &mut self,
        gpu_va_space: u64,
        base: u64,
        length: u64,
    ) -> Result<(), Unavailable> {
        if let Some(tree) = find_tree_mut(gpu_va_space) {
            if !tree.unmap_range(base, length) {
                return Err(Unavailable("allocation failed splitting a GPU page table"));
            }
            if !tree.flush() {
                return Err(Unavailable("GPU page-table invalidation timed out"));
            }
            tree.release_peer_mappings(base, length);
        }
        Ok(())
    }

    fn retain_channel(
        &mut self,
        _gpu_va_space: u64,
        _channel: &RmUserObject,
    ) -> Result<Result<ChannelInfo, NvStatus>, Unavailable> {
        Err(Unavailable("use retain_channel_into"))
    }

    fn retain_channel_into(
        &mut self,
        _gpu_va_space: u64,
        channel: &RmUserObject,
        out: &mut ChannelInfo,
    ) -> Result<NvStatus, Unavailable> {
        // a GA10x channel lives in GSP-RM; its context buffers come from the kernel side (ga10x_objects.rs)
        #[cfg(not(nv_rs_edu_guest))]
        if crate::gsp_route::ga10x_retain_into(channel.client, channel.object, out) {
            return Ok(status::OK);
        }
        let (runlist_id, group_id, _chid, _inst_addr, ctx_vram, ctx_size) =
            match unsafe { rmapi_node::lookup_channel(channel.client, channel.object) } {
                Ok(found) => found,
                Err(st) => return Ok(st),
            };
        // channel_alloc already wrote the exact GV100 PDB words (0x200..0x20c, 0x298, 0x2a0..)
        // via channel_image::PdbWords using the PageDir committed in set_page_directory.
        out.token = (u64::from(channel.client) << 32) | u64::from(channel.object);
        out.runlist_id = runlist_id;
        out.tsg = Some(group_id);
        if runlist_id == 0 && ctx_vram != 0 && ctx_size != 0 {
            out.resources[0] = ChannelResource {
                id: 0,
                descriptor: ctx_vram,
                alignment: PAGE_4K,
                size: ctx_size,
                page_size: PAGE_4K,
            };
            out.resource_count = 1;
        } else {
            out.resource_count = 0;
        }
        Ok(status::OK)
    }

    #[inline(never)]
    fn map_channel_resource(
        &mut self,
        gpu_va_space: u64,
        resource: &ChannelResource,
        va: u64,
    ) -> Result<NvStatus, Unavailable> {
        let Some(tree) = find_tree_mut(gpu_va_space) else {
            return Ok(status::OK);
        };
        if resource.descriptor == 0 || resource.size == 0 {
            return Ok(status::OK);
        }
        // bit 63 of a GA10x resource address marks system memory (the FECS event buffer)
        let (descriptor, video) = (
            resource.descriptor & !(1u64 << 63),
            resource.descriptor >> 63 == 0,
        );
        let pages = resource.size / PAGE_4K;
        for i in 0..pages {
            if !tree.map_page_4k_kind(
                va + i * PAGE_4K,
                descriptor + i * PAGE_4K,
                video,
                Protection::ReadWriteAtomic,
                true,
                mmu_v2::PTE_KIND_PITCH,
            ) {
                return Ok(status::NO_MEMORY);
            }
        }
        unsafe { rmapi_node::flush_gpu_tlb(tree.gpu_id, tree.root_phys) };
        Ok(status::OK)
    }

    fn unmap_channel_resource(
        &mut self,
        gpu_va_space: u64,
        va: u64,
        size: u64,
    ) -> Result<(), Unavailable> {
        if let Some(tree) = find_tree(gpu_va_space) {
            for i in 0..(size / PAGE_4K) {
                tree.unmap_page_4k(va + i * PAGE_4K);
            }
        }
        Ok(())
    }

    fn bind_channel(
        &mut self,
        channel: u64,
        resources: &[(u32, u64)],
    ) -> Result<NvStatus, Unavailable> {
        let client = (channel >> 32) as u32;
        let handle = channel as u32;
        // GA10x: GSP-RM binds the buffers at UVM's VAs (PROMOTE_CTX); the mappings are in place
        #[cfg(not(nv_rs_edu_guest))]
        if let Some(st) = crate::gsp_route::ga10x_bind(client, handle, resources) {
            return Ok(NvStatus(st));
        }
        let gpu_id = match unsafe { rmapi_node::channel_gpu_id(client, handle) } {
            Ok(id) => id,
            Err(st) => return Ok(st),
        };
        if let Some(tree) = find_tree_by_client_and_gpu_mut(client, gpu_id) {
            // Map the 3 global GR circular buffers (BUNDLE_CB, PAGEPOOL, ATTRIBUTE_CB)
            // referenced by the saved golden context image once per V2 VA space, before
            // promoting the channel context so OOM leaves channel state untouched and
            // fails the current bind while preserving retry on a later bind.
            if !resources.is_empty() && !tree.globals_mapped {
                let globals = unsafe { rmapi_node::global_ctx_buffers_phys(gpu_id) };
                if !map_global_ctx_buffers(tree, &globals) {
                    unsafe { rmapi_node::flush_gpu_tlb(tree.gpu_id, tree.root_phys) };
                    return Ok(status::NO_MEMORY);
                }
                tree.globals_mapped = true;
            }
        }
        let (st, gpu_id) = unsafe { rmapi_node::bind_channel_context(client, handle, resources) };
        if let Some(tree) = find_tree_by_client_and_gpu_mut(client, gpu_id) {
            unsafe { rmapi_node::flush_gpu_tlb(tree.gpu_id, tree.root_phys) };
        }
        Ok(st)
    }

    fn stop_channel(&mut self, channel: u64) -> Result<(), Unavailable> {
        let client = (channel >> 32) as u32;
        let handle = channel as u32;
        unsafe { rmapi_node::stop_channel_context(client, handle) };
        Ok(())
    }

    fn release_channel(&mut self, _channel: u64) -> Result<(), Unavailable> {
        Ok(())
    }

    #[inline(never)]
    fn semaphore_pool_alloc(&mut self, base: u64, length: u64) -> Result<NvStatus, Unavailable> {
        let owner = unsafe { *ptr::addr_of!(CURRENT_UVM_FILE) };
        let table = unsafe { &mut *ptr::addr_of_mut!(SEM_POOLS) };
        Ok(table.alloc(owner, base, length))
    }

    fn semaphore_pool_map_kernel(&mut self, _base: u64, _gpu: u8) -> Result<NvStatus, Unavailable> {
        Ok(status::OK)
    }

    #[inline(never)]
    fn semaphore_pool_map_user(
        &mut self,
        base: u64,
        gpu_va_space: u64,
        protection: Protection,
        cached: bool,
    ) -> Result<NvStatus, Unavailable> {
        let owner = unsafe { *ptr::addr_of!(CURRENT_UVM_FILE) };
        let table = unsafe { &*ptr::addr_of!(SEM_POOLS) };
        let Some(pool_idx) = table.find_pool(owner, base) else {
            return Ok(status::INVALID_ADDRESS);
        };
        let Some(tree) = find_tree_mut(gpu_va_space) else {
            return Ok(status::INVALID_STATE);
        };
        for slot in table.pages.iter() {
            if slot.pool == pool_idx as u32 {
                let va = base + u64::from(slot.index) * PAGE_4K;
                let dma = unsafe { nv_rs_uvm_cpu_to_dma(tree.gpu_id, slot.cpu) };
                if dma == 0 || !tree.map_uvm_sysmem_4k(va, dma, protection, cached) {
                    return Ok(status::NO_MEMORY);
                }
            }
        }
        unsafe { rmapi_node::flush_gpu_tlb(tree.gpu_id, tree.root_phys) };
        Ok(status::OK)
    }

    fn semaphore_pool_unmap_user(
        &mut self,
        base: u64,
        gpu_va_space: u64,
    ) -> Result<(), Unavailable> {
        let owner = unsafe { *ptr::addr_of!(CURRENT_UVM_FILE) };
        let table = unsafe { &*ptr::addr_of!(SEM_POOLS) };
        if let Some(pool_idx) = table.find_pool(owner, base) {
            let length = table.pools.as_slice()[pool_idx].length;
            if let Some(tree) = find_tree(gpu_va_space) {
                for i in 0..(length / PAGE_4K) {
                    tree.unmap_page_4k(base + i * PAGE_4K);
                }
                unsafe { rmapi_node::flush_gpu_tlb(tree.gpu_id, tree.root_phys) };
            }
        }
        Ok(())
    }

    fn semaphore_pool_map_cpu(&mut self, base: u64) -> Result<NvStatus, Unavailable> {
        let owner = unsafe { *ptr::addr_of!(CURRENT_UVM_FILE) };
        let vma = unsafe { *ptr::addr_of!(CURRENT_MMAP_VMA) };
        if vma.is_null() {
            return Ok(status::INVALID_STATE);
        }
        let table = unsafe { &*ptr::addr_of!(SEM_POOLS) };
        let Some(pool_idx) = table.find_pool(owner, base) else {
            return Ok(status::INVALID_ADDRESS);
        };
        for slot in table.pages.iter() {
            if slot.pool == pool_idx as u32 {
                let va = base + u64::from(slot.index) * PAGE_4K;
                if unsafe { nv_rs_uvm_insert_page(vma, va, slot.cpu) } != 0 {
                    return Ok(status::NO_MEMORY);
                }
            }
        }
        Ok(status::OK)
    }

    fn semaphore_pool_free(&mut self, base: u64) -> Result<(), Unavailable> {
        let owner = unsafe { *ptr::addr_of!(CURRENT_UVM_FILE) };
        let table = unsafe { &mut *ptr::addr_of_mut!(SEM_POOLS) };
        table.free(owner, base);
        Ok(())
    }

    fn map_sked_reflected(
        &mut self,
        gpu_va_space: u64,
        base: u64,
        length: u64,
    ) -> Result<NvStatus, Unavailable> {
        let Some(tree) = find_tree_mut(gpu_va_space) else {
            return Ok(status::INVALID_STATE);
        };
        let pages = length / PAGE_4K;
        for i in 0..pages {
            if !tree.map_sked_reflected_4k(base + i * PAGE_4K) {
                return Ok(status::NO_MEMORY);
            }
        }
        unsafe { rmapi_node::flush_gpu_tlb(tree.gpu_id, tree.root_phys) };
        Ok(status::OK)
    }

    fn unmap_sked_reflected(
        &mut self,
        gpu_va_space: u64,
        base: u64,
        length: u64,
    ) -> Result<(), Unavailable> {
        if let Some(tree) = find_tree(gpu_va_space) {
            for i in 0..(length / PAGE_4K) {
                tree.unmap_page_4k(base + i * PAGE_4K);
            }
            unsafe { rmapi_node::flush_gpu_tlb(tree.gpu_id, tree.root_phys) };
        }
        Ok(())
    }

    #[inline(never)]
    fn managed_map_cpu_gpu(&mut self, base: u64, length: u64) -> Result<NvStatus, Unavailable> {
        if length == 0 || !length.is_multiple_of(PAGE_4K) || length > MAX_MANAGED_BYTES {
            return Ok(status::NO_MEMORY);
        }
        let vma = unsafe { *ptr::addr_of!(CURRENT_MMAP_VMA) };
        if vma.is_null() {
            return Ok(status::INVALID_STATE);
        }
        let owner = unsafe { *ptr::addr_of!(CURRENT_UVM_FILE) };
        let table = unsafe { &mut *ptr::addr_of_mut!(MANAGED_RANGES) };
        let slot_idx = if let Some(idx) = table.iter().position(|e| !e.active) {
            idx
        } else {
            let Some(idx) = table.push(ManagedRange::empty()) else {
                return Ok(status::NO_MEMORY);
            };
            idx
        };
        let pages = (length / PAGE_4K) as usize;
        let ptr_array = unsafe {
            nv_rs_uvm_kvzalloc(pages.saturating_mul(mem::size_of::<*mut c_void>()))
                .cast::<*mut c_void>()
        };
        if ptr_array.is_null() {
            return Ok(status::NO_MEMORY);
        }
        let on_demand = unsafe { rmapi_node::is_replayable_fault_buffer_enabled() };
        let trees = unsafe { &mut *ptr::addr_of_mut!(PAGE_TREES) };
        let mut allocated = 0usize;
        let mut failed = false;
        for i in 0..pages {
            let mut phys = 0u64;
            let mut cpu: *mut c_void = ptr::null_mut();
            if unsafe { nv_rs_uvm_alloc_pt_page(&mut phys, &mut cpu) } != 0 {
                failed = true;
                break;
            }
            unsafe { ptr::write(ptr_array.add(i), cpu) };
            allocated = i + 1;
            let va = base + (i as u64) * PAGE_4K;
            if unsafe { nv_rs_uvm_insert_page(vma, va, cpu) } != 0 {
                failed = true;
                break;
            }
            if !on_demand {
                for tree in trees.iter_mut() {
                    if tree.active && tree.owner == owner {
                        let dma = unsafe { nv_rs_uvm_cpu_to_dma(tree.gpu_id, cpu) };
                        if dma == 0
                            || !tree.map_uvm_sysmem_4k(va, dma, Protection::ReadWriteAtomic, false)
                        {
                            failed = true;
                            break;
                        }
                    }
                }
            }
            if failed {
                break;
            }
        }
        if failed {
            for i in 0..allocated {
                if !on_demand {
                    for tree in trees.iter() {
                        if tree.active && tree.owner == owner {
                            tree.unmap_page_4k(base + (i as u64) * PAGE_4K);
                        }
                    }
                }
                let cpu = unsafe { ptr::read(ptr_array.add(i)) };
                if !cpu.is_null() {
                    unsafe { nv_rs_uvm_free_pt_page(cpu) };
                }
            }
            unsafe { nv_rs_uvm_kvfree(ptr_array.cast()) };
            if !on_demand {
                for tree in trees.iter() {
                    if tree.active && tree.owner == owner {
                        if !unsafe {
                            rmapi_node::flush_gpu_tlb_trylock(tree.gpu_id, tree.root_phys)
                        } {
                            TLB_FLUSH_PENDING.store(true, core::sync::atomic::Ordering::Release);
                        }
                    }
                }
            }
            return Ok(status::NO_MEMORY);
        }
        if !on_demand {
            for tree in trees.iter() {
                if tree.active && tree.owner == owner {
                    if !unsafe { rmapi_node::flush_gpu_tlb_trylock(tree.gpu_id, tree.root_phys) } {
                        TLB_FLUSH_PENDING.store(true, core::sync::atomic::Ordering::Release);
                    }
                }
            }
        }
        table.as_mut_slice()[slot_idx] = ManagedRange {
            active: true,
            owner,
            base,
            pages: pages as u32,
            cpu_pages: ptr_array,
        };
        if on_demand {
            unsafe { nv_rs_uvm_fault_poll_start() };
        }
        Ok(status::OK)
    }

    fn managed_unmap(&mut self, base: u64) -> Result<(), Unavailable> {
        let owner = unsafe { *ptr::addr_of!(CURRENT_UVM_FILE) };
        let table = unsafe { &mut *ptr::addr_of_mut!(MANAGED_RANGES) };
        if let Some(slot) = table
            .iter_mut()
            .find(|e| e.active && e.owner == owner && e.base == base)
        {
            free_managed_range_slot(slot);
        }
        Ok(())
    }

    fn semaphore_pool_release(&mut self, addr: u64, payload: u32) -> Result<NvStatus, Unavailable> {
        let owner = unsafe { *ptr::addr_of!(CURRENT_UVM_FILE) };
        let table = unsafe { &*ptr::addr_of!(SEM_POOLS) };
        let Some(pool_idx) = table.pools.iter().position(|p| {
            p.active && p.owner == owner && addr >= p.base && addr + 4 <= p.base + p.length
        }) else {
            return Ok(status::INVALID_ADDRESS);
        };
        let rel = addr - table.pools.as_slice()[pool_idx].base;
        let page_idx = (rel / PAGE_4K) as u32;
        let page_off = (rel % PAGE_4K) as u32;
        for slot in table.pages.iter() {
            if slot.pool == pool_idx as u32 && slot.index == page_idx && !slot.cpu.is_null() {
                unsafe { nv_rs_uvm_write32(slot.cpu, page_off, payload) };
                return Ok(status::OK);
            }
        }
        Ok(status::INVALID_ADDRESS)
    }

    #[inline(never)]
    fn managed_prefetch_gpu(
        &mut self,
        gpu_va_space: u64,
        base: u64,
        length: u64,
    ) -> Result<NvStatus, Unavailable> {
        if length == 0 {
            return Ok(status::OK);
        }
        let Some(tree) = find_tree_mut(gpu_va_space) else {
            return Ok(status::INVALID_STATE);
        };
        let table = unsafe { &*ptr::addr_of!(MANAGED_RANGES) };
        let pages = length / PAGE_4K;
        for i in 0..pages {
            let va = base + i * PAGE_4K;
            let Some(range) = table.iter().find(|r| {
                r.active && va >= r.base && va < r.base.saturating_add(u64::from(r.pages) * PAGE_4K)
            }) else {
                return Ok(status::INVALID_ADDRESS);
            };
            let page_idx = ((va - range.base) / PAGE_4K) as usize;
            if range.cpu_pages.is_null() || page_idx >= range.pages as usize {
                return Ok(status::INVALID_ADDRESS);
            }
            let cpu = unsafe { ptr::read(range.cpu_pages.add(page_idx)) };
            if cpu.is_null() {
                return Ok(status::INVALID_ADDRESS);
            }
            let phys = unsafe { nv_rs_uvm_cpu_to_dma(tree.gpu_id, cpu) };
            if phys == 0 {
                return Ok(status::INVALID_ADDRESS);
            }
            if !tree.map_uvm_sysmem_4k(va, phys, Protection::ReadWriteAtomic, false) {
                return Ok(status::NO_MEMORY);
            }
        }
        unsafe { rmapi_node::flush_gpu_tlb(tree.gpu_id, tree.root_phys) };
        Ok(status::OK)
    }

    #[inline(never)]
    fn managed_unmap_gpu(
        &mut self,
        gpu_va_space: u64,
        base: u64,
        length: u64,
    ) -> Result<(), Unavailable> {
        if length == 0 {
            return Ok(());
        }
        if let Some(tree) = find_tree(gpu_va_space) {
            let pages = length / PAGE_4K;
            for i in 0..pages {
                tree.unmap_page_4k(base + i * PAGE_4K);
            }
            unsafe { rmapi_node::flush_gpu_tlb(tree.gpu_id, tree.root_phys) };
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
struct ManagedRange {
    active: bool,
    owner: usize,
    base: u64,
    pages: u32,
    cpu_pages: *mut *mut c_void,
}

impl ManagedRange {
    const fn empty() -> Self {
        Self {
            active: false,
            owner: 0,
            base: 0,
            pages: 0,
            cpu_pages: ptr::null_mut(),
        }
    }
}

static mut MANAGED_RANGES: KernelVec<ManagedRange> = KernelVec::new();
static TLB_FLUSH_PENDING: core::sync::atomic::AtomicBool =
    core::sync::atomic::AtomicBool::new(false);

fn free_managed_range_slot(slot: &mut ManagedRange) {
    if !slot.active {
        return;
    }
    let owner = slot.owner;
    let pages = slot.pages as usize;
    let ptr_array = slot.cpu_pages;
    let base = slot.base;
    let trees = unsafe { &*ptr::addr_of!(PAGE_TREES) };
    for i in 0..pages {
        for tree in trees.iter() {
            if tree.active && tree.owner == owner {
                tree.unmap_page_4k(base + (i as u64) * PAGE_4K);
            }
        }
        if !ptr_array.is_null() {
            let cpu = unsafe { ptr::read(ptr_array.add(i)) };
            if !cpu.is_null() {
                unsafe { nv_rs_uvm_free_pt_page(cpu) };
            }
        }
    }
    if !ptr_array.is_null() {
        unsafe { nv_rs_uvm_kvfree(ptr_array.cast()) };
    }
    for tree in trees.iter() {
        if tree.active && tree.owner == owner {
            if !unsafe { rmapi_node::flush_gpu_tlb_trylock(tree.gpu_id, tree.root_phys) } {
                TLB_FLUSH_PENDING.store(true, core::sync::atomic::Ordering::Release);
            }
        }
    }
    *slot = ManagedRange::empty();
}

fn free_managed_ranges_for_owner(owner: usize) {
    let table = unsafe { &mut *ptr::addr_of_mut!(MANAGED_RANGES) };
    for slot in table.iter_mut() {
        if slot.active && slot.owner == owner {
            free_managed_range_slot(slot);
        }
    }
}

/// On-demand `FaultPageMapper` bridging GV100 replayable MMU faults to `MANAGED_RANGES`
/// and active `PAGE_TREES`.
struct ManagedFaultMapper {
    faulting_gpu_id: u32,
}

impl FaultPageMapper for ManagedFaultMapper {
    fn set_faulting_gpu(&mut self, gpu_id: u32) {
        self.faulting_gpu_id = gpu_id;
    }

    fn map_fault_page(&mut self, fault: &CoalescedFault) -> FaultMapResult {
        let va = fault.page_va;
        let table = unsafe { &*ptr::addr_of!(MANAGED_RANGES) };
        let Some(range) = table.iter().find(|r| {
            r.active && va >= r.base && va < r.base.saturating_add(u64::from(r.pages) * PAGE_4K)
        }) else {
            return FaultMapResult::Cancel;
        };
        let page_idx = ((va - range.base) / PAGE_4K) as usize;
        if range.cpu_pages.is_null() || page_idx >= range.pages as usize {
            return FaultMapResult::Cancel;
        }
        let cpu = unsafe { ptr::read(range.cpu_pages.add(page_idx)) };
        if cpu.is_null() {
            return FaultMapResult::Cancel;
        }
        let aligned_va_opt =
            nv_rs_core::uvm::replayable_faults::coalesce_2m_pmd_base(va, range.base, range.pages);

        let trees = unsafe { &mut *ptr::addr_of_mut!(PAGE_TREES) };
        let mut mapped_any = false;
        let mut mapped_faulting = false;
        let mut target_pdb = 0u64;
        let mut active_trees = 0u32;
        for tree in trees.iter_mut() {
            if !tree.active {
                continue;
            }
            if self.faulting_gpu_id != 0 && tree.gpu_id != self.faulting_gpu_id {
                continue;
            }
            if range.owner != 0 && tree.owner != 0 && tree.owner != range.owner {
                continue;
            }
            {
                active_trees += 1;
                let is_faulting = self.faulting_gpu_id != 0 && tree.gpu_id == self.faulting_gpu_id;
                // Finding A (integrated / unified-memory THP preservation): if the
                // faulting VA lies inside a 2 MiB-aligned sub-range whose 512 backing
                // pages are DMA-contiguous and 2 MiB-aligned on this GPU, install a single
                // 2 MiB PDE0 entry instead of splitting into 512 x 4 KiB PTEs.
                if let Some(aligned_va) = aligned_va_opt {
                    let base_idx = ((aligned_va - range.base) / PAGE_4K) as usize;
                    let base_cpu = unsafe { ptr::read(range.cpu_pages.add(base_idx)) };
                    if !base_cpu.is_null() {
                        let base_dma = unsafe { nv_rs_uvm_cpu_to_dma(tree.gpu_id, base_cpu) };
                        if base_dma != 0 && (base_dma & (PAGE_2M - 1)) == 0 {
                            let mut contiguous = true;
                            for i in 1..512usize {
                                let c = unsafe { ptr::read(range.cpu_pages.add(base_idx + i)) };
                                if c.is_null()
                                    || unsafe { nv_rs_uvm_cpu_to_dma(tree.gpu_id, c) }
                                        != base_dma + (i as u64) * PAGE_4K
                                {
                                    contiguous = false;
                                    break;
                                }
                            }
                            if contiguous {
                                let pte = tree.format.uvm_sysmem_pte(
                                    base_dma,
                                    Protection::ReadWriteAtomic,
                                    false,
                                );
                                if tree.write_pte_2m(aligned_va, pte) == HugeMapResult::Mapped {
                                    mapped_any = true;
                                    if is_faulting {
                                        mapped_faulting = true;
                                    }
                                    target_pdb = tree.root_phys;
                                    continue;
                                }
                            }
                        }
                    }
                }
                let dma = unsafe { nv_rs_uvm_cpu_to_dma(tree.gpu_id, cpu) };
                if dma != 0 && tree.map_uvm_sysmem_4k(va, dma, Protection::ReadWriteAtomic, false) {
                    mapped_any = true;
                    if is_faulting {
                        mapped_faulting = true;
                    }
                    target_pdb = tree.root_phys;
                }
            }
        }
        let ok = if self.faulting_gpu_id != 0 {
            mapped_faulting
        } else {
            mapped_any
        };
        if !ok {
            return FaultMapResult::Cancel;
        }
        let pdb_phys = if active_trees == 1 { target_pdb } else { 0 };
        FaultMapResult::Mapped { pdb_phys }
    }
}

/// Services pending GV100 replayable MMU faults under `nv_rs_uvm_lock`.
/// Returns the raw fault packet count serviced in this pass.
///
/// # Safety
/// Caller holds `nv_rs_uvm_lock`; `pages_mapped_out` and `replays_out` are optional writable pointers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nv_rs_uvm_service_replayable_faults(
    pages_mapped_out: *mut u32,
    replays_out: *mut u32,
    cancelled_gpu_id_out: *mut u32,
    cancelled_inst_ptr_out: *mut u64,
    cancelled_va_out: *mut u64,
) -> u32 {
    unsafe {
        if !cancelled_gpu_id_out.is_null() {
            ptr::write(cancelled_gpu_id_out, 0);
        }
        if !cancelled_inst_ptr_out.is_null() {
            ptr::write(cancelled_inst_ptr_out, 0);
        }
        if !cancelled_va_out.is_null() {
            ptr::write(cancelled_va_out, 0);
        }
        let mut mapper = ManagedFaultMapper { faulting_gpu_id: 0 };
        if let Some((summary, cancelled_gpu_id)) =
            rmapi_node::service_replayable_faults(&mut mapper)
        {
            if !pages_mapped_out.is_null() {
                ptr::write(pages_mapped_out, summary.pages_mapped);
            }
            if !replays_out.is_null() {
                ptr::write(
                    replays_out,
                    u32::from(
                        summary.replay_issued
                            != nv_rs_core::uvm::replayable_faults::ReplayType::None,
                    ),
                );
            }
            if let Some(fatal) = summary.first_cancelled {
                if !cancelled_gpu_id_out.is_null() {
                    ptr::write(cancelled_gpu_id_out, cancelled_gpu_id);
                }
                if !cancelled_inst_ptr_out.is_null() {
                    ptr::write(cancelled_inst_ptr_out, fatal.inst_ptr);
                }
                if !cancelled_va_out.is_null() {
                    ptr::write(cancelled_va_out, fatal.page_va);
                }
            }
            summary.raw_fetched
        } else {
            0
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn nv_rs_uvm_file_size() -> usize {
    mem::size_of::<UvmFile>()
}

#[unsafe(no_mangle)]
pub extern "C" fn nv_rs_uvm_file_align() -> usize {
    mem::align_of::<UvmFile>()
}

/// # Safety
/// `file` is exclusive writable storage of `nv_rs_uvm_file_size()` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nv_rs_uvm_file_init(file: *mut UvmFile) -> i32 {
    unsafe {
        if !valid(file) {
            return EINVAL;
        }
        let src = ptr::addr_of!(EMPTY).cast::<mem::MaybeUninit<u8>>();
        let dst = file.cast::<mem::MaybeUninit<u8>>();
        for i in 0..mem::size_of::<UvmFile>() {
            ptr::write_volatile(dst.add(i), ptr::read_volatile(src.add(i)));
        }
        0
    }
}

fn user_abi() -> ioctl::UserAbi {
    unsafe extern "C" {
        fn nv_rs_uvm_compact_abi() -> bool;
    }
    if unsafe { nv_rs_uvm_compact_abi() } {
        ioctl::UserAbi::R615
    } else {
        ioctl::UserAbi::R580
    }
}

/// Returns 0 and writes `size` for a known UVM ioctl, 1 for `UVM_DEINITIALIZE` (no copy),
/// or `-ENOSYS` for an unknown command.
///
/// # Safety
/// `size` is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nv_rs_uvm_route_size(command: u32, size: *mut usize) -> i32 {
    unsafe {
        if size.is_null() {
            return EINVAL;
        }
        if command == ioctl::UVM_DEINITIALIZE {
            ptr::write(size, 0);
            return 1;
        }
        match ioctl::user_route(user_abi(), command) {
            Some(route) => {
                ptr::write(size, route.size);
                0
            }
            None => ENOSYS,
        }
    }
}

/// # Safety
/// `file` was initialized; `block` holds `length` bytes; `mm_other` is either null or
/// another initialized `UvmFile` distinct from `file`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nv_rs_uvm_file_ioctl(
    file: *mut UvmFile,
    command: u32,
    block: *mut u8,
    length: usize,
    mm_same: bool,
    mm_other: *mut UvmFile,
) -> i32 {
    unsafe {
        if !valid(file) || (block.is_null() && length != 0) {
            return EINVAL;
        }
        if TLB_FLUSH_PENDING.swap(false, core::sync::atomic::Ordering::AcqRel) {
            let trees = &*ptr::addr_of!(PAGE_TREES);
            for tree in trees.iter() {
                if tree.active {
                    rmapi_node::flush_gpu_tlb(tree.gpu_id, tree.root_phys);
                }
            }
        }
        let slice = if length == 0 {
            &mut []
        } else {
            slice::from_raw_parts_mut(block, length)
        };
        let other = if !mm_other.is_null() && valid(mm_other) && mm_other != file {
            Some(&mut *mm_other)
        } else {
            None
        };
        let mut backend = KernelUvmBackend;
        *ptr::addr_of_mut!(CURRENT_UVM_FILE) = file as usize;
        let rc = match (&mut *file).ioctl(
            &Environment {
                user_abi: user_abi(),
                ..Environment::PROPRIETARY_BUILD
            },
            &mut backend,
            command,
            slice,
            mm_same,
            other,
        ) {
            Ok(rc) => rc,
            Err(_) => EOPNOTSUPP,
        };
        *ptr::addr_of_mut!(CURRENT_UVM_FILE) = 0;
        rc
    }
}

/// # Safety
/// `offset` is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nv_rs_uvm_route_status_offset(command: u32, offset: *mut usize) -> i32 {
    unsafe {
        if offset.is_null() {
            return EINVAL;
        }
        match ioctl::user_route(user_abi(), command) {
            Some(route) => {
                ptr::write(offset, route.status);
                0
            }
            None => ENOSYS,
        }
    }
}

/// # Safety
/// `file` was initialized; `vma` is the kernel `struct vm_area_struct *`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nv_rs_uvm_file_mmap(
    file: *mut UvmFile,
    vma: *mut c_void,
    start: u64,
    end: u64,
    offset: u64,
    shared_rw: bool,
    same_mm: bool,
) -> i32 {
    unsafe {
        if !valid(file) || vma.is_null() {
            return EINVAL;
        }
        *ptr::addr_of_mut!(CURRENT_MMAP_VMA) = vma;
        *ptr::addr_of_mut!(CURRENT_UVM_FILE) = file as usize;
        let mut backend = KernelUvmBackend;
        let desc = Vma {
            start,
            end,
            offset,
            shared_rw,
            same_mm,
        };
        let rc = match (&mut *file).mmap(&Environment::PROPRIETARY_BUILD, &mut backend, &desc) {
            Ok(rc) => rc,
            Err(_) => EOPNOTSUPP,
        };
        *ptr::addr_of_mut!(CURRENT_UVM_FILE) = 0;
        *ptr::addr_of_mut!(CURRENT_MMAP_VMA) = ptr::null_mut();
        rc
    }
}

/// # Safety
/// `file` was initialized.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nv_rs_uvm_file_vma_closed(file: *mut UvmFile, start: u64) {
    unsafe {
        if !valid(file) {
            return;
        }
        *ptr::addr_of_mut!(CURRENT_UVM_FILE) = file as usize;
        let mut backend = KernelUvmBackend;
        (&mut *file).vma_closed(&mut backend, start);
        *ptr::addr_of_mut!(CURRENT_UVM_FILE) = 0;
    }
}

/// # Safety
/// `file` was initialized.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nv_rs_uvm_file_release(file: *mut UvmFile) {
    unsafe {
        if !valid(file) {
            return;
        }
        let owner = file as usize;
        *ptr::addr_of_mut!(CURRENT_UVM_FILE) = owner;
        let mut backend = KernelUvmBackend;
        let _ = (&mut *file).release(&mut backend);
        (&mut *ptr::addr_of_mut!(SEM_POOLS)).free_all_for_owner(owner);
        free_managed_ranges_for_owner(owner);
        *ptr::addr_of_mut!(CURRENT_UVM_FILE) = 0;
    }
}

/// Releases all dynamically allocated UVM kernel slabs on module unload.
///
/// # Safety
/// Caller holds `nv_rs_uvm_lock` after deregistering `/dev/nvidia-rs-uvm` and stopping fault polling.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nv_rs_uvm_node_cleanup() {
    unsafe {
        let ranges = &mut *ptr::addr_of_mut!(MANAGED_RANGES);
        for slot in ranges.iter_mut() {
            free_managed_range_slot(slot);
        }
        ranges.clear_and_free();

        (&mut *ptr::addr_of_mut!(SEM_POOLS)).destroy_all();

        let trees = &mut *ptr::addr_of_mut!(PAGE_TREES);
        for tree in trees.iter_mut() {
            if tree.active {
                tree.destroy();
            } else {
                tree.pages.clear_and_free();
            }
        }
        trees.clear_and_free();
    }
}
