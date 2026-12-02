use nv_rs_core::gpu::ga10x_gsp::bar1_layout;

#[test]
fn partial_bar1_directory_covers_only_installed_memory() {
    assert_eq!(bar1_layout(256 << 20, 16 << 30), Some((256 << 20, 1)));
    assert_eq!(
        bar1_layout(2 << 30, (513 << 20) + 4096),
        Some((512 << 20, 1))
    );
    assert_eq!(bar1_layout(1 << 30, 1 << 30), Some((1 << 30, 2)));
    assert_eq!(bar1_layout(512 << 30, 512 << 30), None);
    assert_eq!(bar1_layout(1 << 20, 16 << 30), None);
}

use nv_rs_core::gpu::chip_arch::profile_for;
use nv_rs_core::uvm::mmu_v3::Aperture;
use nv_rs_core::uvm::page_table::PageTableFormat;
use nv_rs_core::uvm::va_space::Protection;

#[test]
fn uvm_owned_system_pages_use_the_architecture_memory_kind() {
    for dma in [0x1_4321_0000, 0x1234_5678_9000] {
        // R615 mem_pte_maker -> make_pte_hopper, with access counters at the HAL default.
        for (prot, uncached, cached) in [
            (Protection::ReadOnly, 0x66d, 0x665),
            (Protection::ReadWrite, 0x64d, 0x645),
            (Protection::ReadWriteAtomic, 0x60d, 0x605),
        ] {
            assert_eq!(
                PageTableFormat::V3.uvm_sysmem_pte(dma, prot, false),
                dma | uncached
            );
            assert_eq!(
                PageTableFormat::V3.uvm_sysmem_pte(dma, prot, true),
                dma | cached
            );
        }
        assert_eq!(
            PageTableFormat::V2.uvm_sysmem_pte(dma, Protection::ReadWriteAtomic, false),
            (dma >> 4) | 0xd
        );
    }
}

#[test]
fn gb206_directory_walk_preserves_high_va_and_leaf_address_bits() {
    let mmu = PageTableFormat::for_mmu(profile_for(0x1b, 6).unwrap().mmu_format).unwrap();
    assert_eq!(mmu.dir_shifts(), &[56, 47, 38, 29, 21]);
    let va = (1 << 56) | (0x135 << 47) | (0x89 << 38) | (0xa1 << 29) | (0xe7 << 21);
    let slots: Vec<_> = (0..5).map(|depth| mmu.dir_index(va, depth)).collect();
    assert_eq!(slots, [1, 0x135, 0x89, 0xa1, 0xe7]);
    assert_eq!(mmu.root_entries(), 2);
    let phys = 0xe_1234_5000;
    let entry = mmu.directory(phys, true);
    assert_eq!(entry, phys | 0xa);
    assert_eq!(mmu.video_child(entry, false), Some(phys));
    assert_eq!(mmu.video_child(0x1234_560a, true), Some(0x1234_5600));
    assert_eq!(mmu.video_child(mmu.directory(phys, false), false), None);
    let leaf = mmu
        .pte(
            phys,
            Aperture::Video,
            Protection::ReadWriteAtomic,
            true,
            0xfe,
        )
        .unwrap();
    assert_eq!(leaf, phys | 0x681);
    assert_eq!(mmu.video_child(leaf, false), None);
    let peer = mmu
        .pte(phys, Aperture::Peer(3), Protection::ReadWrite, false, 0)
        .unwrap();
    assert_eq!(peer, (3 << 61) | phys | 0xcb);
    assert_eq!(mmu.sked_pte(), 0xf0f);
}

#[test]
fn ga102_page_directory_and_leaves_keep_the_original_wire_format() {
    let mmu = PageTableFormat::for_mmu(profile_for(0x17, 2).unwrap().mmu_format).unwrap();
    assert_eq!(mmu.dir_shifts(), &[47, 38, 29, 21]);
    assert_eq!(mmu.root_entries(), 4);
    let phys = 0x1_4321_0000u64;
    assert_eq!(mmu.directory(phys, true), (phys >> 4) | 2);
    assert_eq!(mmu.directory(phys, false), (phys >> 4) | 0xc);
    assert_eq!(
        mmu.video_child(mmu.directory(phys, true), false),
        Some(phys)
    );
    assert_eq!(
        mmu.pte(phys, Aperture::Video, Protection::ReadWriteAtomic, true, 0),
        Some((phys >> 4) | 1)
    );
}

#[test]
fn bar1_tables_translate_both_edges_of_256_mib_and_leave_the_next_page_invalid() {
    use nv_rs_core::uvm::va_space::GpuProperties;
    use std::collections::BTreeMap;

    let props = GpuProperties::gb20x(1, [42; 16]);
    assert_eq!((props.va_bits, props.max_channel_va), (57, 1 << 57));
    assert_eq!(
        props.page_sizes,
        (512 << 20) | (2 << 20) | (64 << 10) | 4096
    );

    for format in [PageTableFormat::V2, PageTableFormat::V3] {
        let (_, dirs) = bar1_layout(256 << 20, 16 << 30).unwrap();
        let base = 0x3_f010_0000;
        let mut vram = BTreeMap::new();
        format.write_bar1_tables(base, 256 << 20, dirs, |p, e| {
            vram.insert(p, e);
        });
        // Independent hardware walk: V2 begins at PD2 after the published root, V3 at PD3.
        let shifts: &[u8] = match format {
            PageTableFormat::V2 => &[38, 29],
            PageTableFormat::V3 => &[47, 38, 29],
        };
        let walk = |va| {
            let mut table = base;
            for shift in shifts {
                let entry = vram
                    .get(&(table + ((va >> shift) & 511u64) * 8u64))
                    .copied()?;
                assert_eq!(entry & 7, 2);
                table = if format == PageTableFormat::V2 {
                    (entry >> 8) << 12
                } else {
                    entry & 0x000f_ffff_ffff_f000
                };
            }
            let leaf = vram
                .get(&(table + ((va >> 21) & 255u64) * 16u64))
                .copied()?;
            assert_eq!(leaf & 7, 1);
            let pa = if format == PageTableFormat::V2 {
                (leaf >> 8) << 12
            } else {
                leaf & 0x0000_00ff_ffff_f000
            };
            Some(pa | (va & ((2u64 << 20) - 1)))
        };
        assert_eq!(walk(0u64), Some(0));
        assert_eq!(walk((256u64 << 20) - 1), Some((256u64 << 20) - 1));
        assert_eq!(walk(256u64 << 20), None);
        let pages = format.dir_shifts().len() as u64 - 2 + dirs;
        assert!(vram
            .keys()
            .all(|&p| (base..base + pages * 4096).contains(&p)));
    }
}

#[test]
fn peer_pte_uses_requester_dma_address_with_checked_bar_window() {
    use nv_rs_core::gpu::multi_gpu::PeerDmaWindow;
    let w = PeerDmaWindow {
        bar_phys: 0x6000_0000,
        dma: 0x1_b000_0000,
        bytes: 0x20000,
    };
    assert_eq!(w.address(0x6000_1000, 0x3000), Some(0x1_b000_1000));
    assert_eq!(w.address(0x6001_f000, 4096), Some(0x1_b001_f000));
    assert_eq!(w.address(0x5fff_f000, 4096), None);
    assert_eq!(w.address(0x6001_f000, 8192), None);
    assert_eq!(w.address(0x6000_0000, 0), None);
    assert_eq!(
        PeerDmaWindow {
            dma: u64::MAX - 4095,
            ..w
        }
        .address(0x6000_1000, 4096),
        None
    );
}

#[test]
fn replacing_a_single_peer_page_keeps_neighbors_and_submission_attributes() {
    let base_pa = 0x1_8800_0000;
    for format in [PageTableFormat::V2, PageTableFormat::V3] {
        let large = format
            .pte(base_pa, Aperture::Peer(2), Protection::ReadOnly, false, 0)
            .unwrap();
        for page in [0, 1, 257, 511] {
            assert_eq!(
                format.split_2m_pte(large, page),
                format.pte(
                    base_pa + u64::from(page) * 4096,
                    Aperture::Peer(2),
                    Protection::ReadOnly,
                    false,
                    0
                )
            );
        }
        assert_eq!(format.split_2m_pte(0, 1), None);
        assert_eq!(format.split_2m_pte(large, 512), None);
    }
}

#[test]
fn gb206_usermode_bar1_maps_only_unprivileged_message_pages() {
    use std::collections::BTreeMap;
    let format = PageTableFormat::V3;
    let (len, dirs) = bar1_layout(256 << 20, 16 << 30).unwrap();
    let root = 0x3_f010_0000;
    let mut table = BTreeMap::new();
    format.write_bar1_tables(root, len, dirs, |address, entry| {
        table.insert(address, entry);
    });
    let end = format.write_gb206_bar1_doorbell(root, len, dirs, |address, entry| {
        table.insert(address, entry);
    });
    assert_eq!(end, Some(len - 65536));
    // Independently walk the device's last 2 MiB. The framebuffer precedes the
    // 16 doorbell pages. A system page without SMSKED_MESSAGE is a different target.
    let mut pd = root;
    for shift in [47, 38, 29] {
        pd = table[&(pd + (((len - 1) >> shift) & 511) * 8)] & 0x000f_ffff_ffff_f000;
    }
    let last = pd + (((len - 1) >> 21) & 255) * 16;
    assert_eq!(table[&last] & 1, 0, "large leaf covers the doorbell");
    let pt = table[&(last + 8)] & 0x000f_ffff_ffff_f000;
    for index in 0..512 {
        let expected = if index < 496 {
            ((len - (2 << 20)) + index * 4096) | 0x81
        } else {
            (0x30000 + (index - 496) * 4096) | 0xf8d
        };
        assert_eq!(table[&(pt + index * 8)], expected, "subpage {index}");
    }
    assert_eq!(table[&(last - 16)], (len - (4 << 20)) | 0x81);
    assert!(!table.contains_key(&(last + 16)));
}

#[test]
fn gb206_usermode_bar1_rejects_invalid_table_geometry_before_writing() {
    for (format, base, len, dirs) in [
        (PageTableFormat::V2, 0x1000, 2 << 20, 1),
        (PageTableFormat::V3, 0x1001, 2 << 20, 1),
        (PageTableFormat::V3, u64::MAX - 4095, 2 << 20, 1),
        (PageTableFormat::V3, 0x1000, 256 << 30, 1),
        (PageTableFormat::V3, 0x1000, 512 << 30, 1024),
    ] {
        assert_eq!(
            format
                .write_gb206_bar1_doorbell(base, len, dirs, |_, _| panic!("unexpected PTE write")),
            None
        );
    }
}
