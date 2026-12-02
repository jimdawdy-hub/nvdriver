//! Directory geometry and entry formats for kernel-owned GPU page tables.
//! GB20x selects the Hopper MMU in the R615 UVM HAL table.
use crate::gpu::chip_arch::MmuFormat;
use crate::uvm::mmu_v3::Aperture;
use crate::uvm::va_space::Protection;
use crate::uvm::{mmu_v2, mmu_v3};

/// Size of the unprivileged NV_VIRTUAL_FUNCTION window used by GB206 USERMODE.
pub const GB206_VF_BYTES: u64 = 0x10000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PageTableFormat {
    V2 = 0,
    V3,
}

impl PageTableFormat {
    pub const fn for_mmu(mmu: MmuFormat) -> Option<Self> {
        match mmu {
            MmuFormat::Ver1 => None,
            MmuFormat::Ver2 => Some(Self::V2),
            MmuFormat::Ver3 => Some(Self::V3),
        }
    }

    pub const fn dir_shifts(self) -> &'static [u32] {
        match self {
            Self::V2 => &[47, 38, 29, 21],
            Self::V3 => &[56, 47, 38, 29, 21],
        }
    }

    pub const fn root_entries(self) -> u16 {
        match self {
            Self::V2 => 4,
            Self::V3 => 2,
        }
    }

    pub const fn va_bits(self) -> u32 {
        self.dir_shifts()[0] + self.root_entries().ilog2()
    }

    pub fn entries(self, depth: usize) -> u16 {
        if depth == 0 {
            self.root_entries()
        } else if depth + 1 == self.dir_shifts().len() {
            256
        } else {
            512
        }
    }

    pub fn dir_index(self, va: u64, depth: usize) -> u16 {
        (va >> self.dir_shifts()[depth]) as u16 & (self.entries(depth) - 1)
    }

    /// For 4 KiB-aligned child tables this also encodes the small half of PDE0.
    pub const fn directory(self, phys: u64, video: bool) -> u64 {
        match self {
            Self::V2 if video => (phys >> 4) | mmu_v2::PDE_APERTURE_VIDEO_MEMORY,
            Self::V2 => mmu_v2::make_single_pde(phys, false),
            Self::V3 => mmu_v3::make_single_pde(Some((phys, video)), true),
        }
    }

    /// A directory pointing to local VRAM. PDE0's 64 KiB table can be 256-byte aligned.
    pub const fn video_child(self, entry: u64, big_half: bool) -> Option<u64> {
        if entry & 7 != mmu_v2::PDE_APERTURE_VIDEO_MEMORY {
            return None;
        }
        Some(match self {
            Self::V2 => ((entry >> 8) & ((1 << 46) - 1)) << 12,
            Self::V3 if big_half => entry & 0x000f_ffff_ffff_ff00,
            Self::V3 => entry & 0x000f_ffff_ffff_f000,
        })
    }

    /// The allocation supplies the kind. Pre-Turing generic and SKED aliases are translated on v3.
    pub const fn pte(
        self,
        phys: u64,
        aperture: Aperture,
        prot: Protection,
        cached: bool,
        kind: u64,
    ) -> Option<u64> {
        Some(match self {
            Self::V2 => match aperture {
                Aperture::Peer(id) => mmu_v2::make_pte_peer_4k_kind(phys, id, prot, cached, kind),
                Aperture::Video => mmu_v2::make_pte_4k_kind(phys, true, prot, cached, kind),
                Aperture::SystemCoherent => {
                    mmu_v2::make_pte_4k_kind(phys, false, prot, cached, kind)
                }
                Aperture::SystemNonCoherent => {
                    mmu_v2::make_pte_4k_kind(phys, false, prot, cached, kind) | 2
                }
            },
            Self::V3 => {
                let kind = match kind {
                    mmu_v2::PTE_KIND_GENERIC_16BX2 => mmu_v3::PTE_KIND_GENERIC_MEMORY,
                    mmu_v2::PTE_KIND_SMSKED_MESSAGE => mmu_v3::PTE_KIND_SMSKED_MESSAGE,
                    0..=15 => kind,
                    _ => return None,
                };
                let pte = mmu_v3::make_pte(aperture, phys, prot, cached, false);
                (pte & !(0xf << 8)) | (kind << 8)
            }
        })
    }

    /// UVM's mem_pte_maker supplies only cacheability to the architecture HAL.
    pub const fn uvm_sysmem_pte(self, dma: u64, prot: Protection, cached: bool) -> u64 {
        match self {
            Self::V2 => mmu_v2::make_pte_4k(dma, false, prot, cached),
            Self::V3 => mmu_v3::make_pte(Aperture::SystemCoherent, dma, prot, cached, true),
        }
    }

    /// Resolve one 4 KiB subpage of a 2 MiB leaf without changing its aperture, peer ID or protections.
    pub const fn split_2m_pte(self, large: u64, page: u16) -> Option<u64> {
        let shift = match self {
            Self::V2 => 8,
            Self::V3 => 12,
        };
        if large & 1 == 0 || page >= 512 || large & (511 << shift) != 0 {
            return None;
        }
        Some(large | ((page as u64) << shift))
    }

    /// Populate zeroed intermediate directories and the pitched 2 MiB leaves below the BAR1 root.
    /// `bar1_layout` supplies the length and number of leaf directories.
    pub fn write_bar1_tables(
        self,
        base: u64,
        len: u64,
        directories: u64,
        mut write: impl FnMut(u64, u64),
    ) {
        let upper = self.dir_shifts().len() as u64 - 2;
        let pd0 = base + (upper << 12);
        let pd1 = pd0 - 4096;
        for i in 0..(len >> 21) {
            let pa = i << 21;
            let leaf = match self {
                Self::V2 => (pa >> 4) | 1,
                Self::V3 => {
                    let pte = mmu_v3::make_pte(
                        Aperture::Video,
                        pa,
                        Protection::ReadWriteAtomic,
                        true,
                        false,
                    );
                    (pte & !(0xf << 8)) | (mmu_v3::PTE_KIND_PITCH << 8)
                }
            };
            write(pd0 + 16 * i, leaf);
        }
        for i in 0..directories {
            write(pd1 + 8 * i, self.directory(pd0 + (i << 12), true));
        }
        for i in 0..upper - 1 {
            write(
                base + (i << 12),
                self.directory(base + ((i + 1) << 12), true),
            );
        }
    }

    /// Replace the last 64 KiB of a GB206 BAR1 identity map with the public VF
    /// message window (kfifoConstructUsermodeMemdescs_GH100). The extra 4 KiB
    /// table follows the identity directories. Returns the remaining VRAM extent.
    pub fn write_gb206_bar1_doorbell(
        self,
        base: u64,
        len: u64,
        directories: u64,
        mut write: impl FnMut(u64, u64),
    ) -> Option<u64> {
        if self != Self::V3
            || base & 4095 != 0
            || crate::gpu::ga10x_gsp::bar1_layout(len, len) != Some((len, directories))
        {
            return None;
        }
        let pd0 = base.checked_add(3 * 4096)?;
        let small = pd0.checked_add(directories.checked_mul(4096)?)?;
        small.checked_add(4096)?;
        let last = pd0 + 16 * ((len >> 21) - 1);
        let doorbell = len - GB206_VF_BYTES;
        for page in 0..512 {
            let va = len - (2 << 20) + page * 4096;
            let pte = if va < doorbell {
                self.pte(
                    va,
                    Aperture::Video,
                    Protection::ReadWriteAtomic,
                    true,
                    mmu_v3::PTE_KIND_PITCH,
                )?
            } else {
                // These are hardware messages at fixed unprivileged VF offsets.
                self.pte(
                    0x30000 + (va - doorbell),
                    Aperture::SystemCoherent,
                    Protection::ReadWriteAtomic,
                    false,
                    mmu_v3::PTE_KIND_SMSKED_MESSAGE,
                )?
            };
            write(small + 8 * page, pte);
        }
        let [big, small] = mmu_v3::make_dual_pde(None, Some((small, true)), true);
        write(last, big);
        write(last + 8, small);
        Some(doorbell)
    }

    pub const fn sked_pte(self) -> u64 {
        match self {
            Self::V2 => mmu_v2::make_sked_reflected_pte(),
            Self::V3 => mmu_v3::make_sked_reflected_pte(),
        }
    }
}
