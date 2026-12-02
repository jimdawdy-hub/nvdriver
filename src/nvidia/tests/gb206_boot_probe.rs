use nv_rs_core::gpu::{
    chip_arch::BootId,
    ga10x_gsp::parse_riscv_bootloader,
    gsp_boot::{GspFirmwareChipFamily, GspFwWprMeta},
    gsp_image::GspFwRelease,
    gsp_rpc::GspAbiVersion,
    gsp_transport::{prepare_gsp_boot, prepare_gsp_boot_with_ucode, GspBootConfig},
    gsp_ucode::{bootloader_firmware_name_for_release, external_bootloader},
};
use std::{env, fs, path::PathBuf};

fn firmware(relative: &str) -> Vec<u8> {
    let root =
        PathBuf::from(env::var_os("NVDRIVER_FIRMWARE_ROOT").expect("set NVDRIVER_FIRMWARE_ROOT"));
    fs::read(root.join(relative)).unwrap()
}

#[test]
#[ignore = "requires NVIDIA 620.73.04 production firmware"]
fn release_matched_external_ucodes_and_radix3_size() {
    use nv_rs_core::gpu::{ga10x_gsp::Radix3, gsp_image::ucodes_header};
    let release = GspFwRelease::V620_73_04;
    let bytes = firmware(release.gb20x_ucodes_path().unwrap());
    assert_eq!(bytes.len(), 56_128_512);
    assert_eq!(ucodes_header(&bytes), Some((1223, 0x1d25_8e32_fe00_3951)));
    assert_eq!(Radix3::new(bytes.len() as u64).unwrap().image_pages, 13_704);
    assert_eq!(
        GspFwRelease::V620_70_06.gb20x_ucodes_path(),
        Some("nvidia/620.70.06/ucodes_ga10x.bin")
    );
    assert_eq!(GspFwRelease::V580_178_04.gb20x_ucodes_path(), None);
    assert!(ucodes_header(&bytes[..24]).is_none());
    assert!(ucodes_header(&firmware("nvidia/620.73.04/gsp_ga10x.bin")).is_none());
}

#[test]
#[ignore = "requires NVIDIA 620.73.04 production firmware"]
fn signed_bootloader_descriptor() {
    let bytes = firmware("nvidia/gb206/gsp/bootloader-620.73.04.bin");
    let (image, code, data, manifest) = parse_riscv_bootloader(&bytes).unwrap();
    assert_eq!(
        (image.len(), code, data, manifest),
        (0x47000, 0xf200, 0xa00, 0)
    );
}

#[test]
#[ignore = "requires NVIDIA 620.73.04 production firmware"]
fn external_offsets_reach_boot_metadata() {
    let boot_id = BootId::from_pmc_boot(0x1b60_00a1, 0x1b6a_1000);
    let family = GspFirmwareChipFamily::from_boot_id(&boot_id);
    assert_eq!(family, GspFirmwareChipFamily::Gb20x);
    let release = GspFwRelease::V620_73_04;
    let name = bootloader_firmware_name_for_release(family, release);
    assert_eq!(name, "nvidia/gb202/gsp/bootloader-620.73.04.bin");
    let bl = firmware(name);
    let ucode = external_bootloader(&bl, family, release).unwrap();
    assert_eq!(ucode.image, &bl[120..120 + 0x47000]);
    let (image, code, data, manifest) = parse_riscv_bootloader(&bl).unwrap();
    let cfg = GspBootConfig {
        boot_id,
        fb_size: 16_u64 << 30,
        wpr_meta_dma: 0x1000_0000,
        radix3_elf_dma: 0x1100_0000,
        bootloader_dma: 0x1200_0000,
        bootloader_size: image.len() as u64,
        signature_dma: 0x1300_0000,
        crash_report_dma: 0x1400_0000,
        crash_report_size: 4096,
        ring_pages: 4,
        max_poll_iters: 16,
        confidential_compute: false,
    };
    let gsp = firmware("nvidia/620.73.04/gsp_ga10x.bin");
    let mut meta = GspFwWprMeta::zeroed();
    assert!(prepare_gsp_boot(&gsp, &cfg, &mut meta, GspAbiVersion::R620).is_err());
    prepare_gsp_boot_with_ucode(&gsp, &cfg, &mut meta, GspAbiVersion::R620, Some(ucode)).unwrap();
    assert_eq!(meta.size_of_bootloader, ucode.image.len() as u64);
    assert_eq!(meta.pmu_reserved_size, 9 << 20);
    assert_eq!(meta.vga_workspace_size, 128 << 10);
    assert_eq!(meta.frts_size, 1 << 20);
    assert_eq!(meta.non_wpr_heap_size, 0x135_0000);
    assert_eq!(meta.gsp_fw_heap_size, 178 << 20);
    assert_eq!(meta.paging_config, 0);
    let mut wire = [0; 256];
    meta.write_le_bytes(&mut wire).unwrap();
    assert_eq!(&wire[0xe0..0xe8], &cfg.crash_report_dma.to_le_bytes());
    assert_eq!(&wire[0xe8..0xec], &cfg.crash_report_size.to_le_bytes());
    assert_eq!(
        (
            meta.bootloader_code_offset,
            meta.bootloader_data_offset,
            meta.bootloader_manifest_offset
        ),
        (u64::from(code), u64::from(data), u64::from(manifest))
    );
}

#[test]
fn discrete_blackwell_requires_an_external_descriptor_for_r620() {
    let family = GspFirmwareChipFamily::Gb20x;
    let raw = [1u8, 2, 3, 4];
    assert!(external_bootloader(&raw, family, GspFwRelease::V620_70_06).is_err());
    assert_eq!(
        bootloader_firmware_name_for_release(family, GspFwRelease::V620_70_06),
        "nvidia/gb202/gsp/bootloader-620.70.06.bin"
    );
    assert_eq!(
        external_bootloader(&raw, family, GspFwRelease::V580_178_04)
            .unwrap()
            .image,
        &raw
    );
}

#[test]
fn gb206_flush_uses_a_byte_address_in_fbhub() {
    use nv_rs_core::gpu::ga10x_gsp::gb20x_sysmem_flush;
    assert_eq!(
        gb20x_sysmem_flush(0x000a_bcde_1234_5000).unwrap(),
        [(0x8a_1d5c, 0xabcde), (0x8a_1d58, 0x1234_5000)]
    );
    assert_eq!(
        gb20x_sysmem_flush(0).unwrap(),
        [(0x8a_1d5c, 0), (0x8a_1d58, 0)]
    );
    assert!(gb20x_sysmem_flush(1 << 52).is_err());
    assert!(gb20x_sysmem_flush(0x1001).is_err());
}
