use nv_rs_core::gpu::gb20x_fsp::{
    boot_arguments, FmcImage, SysmemDmaTarget, ARG_BYTES, COT_PACKET_BYTES,
};

fn firmware() -> Vec<u8> {
    let root = std::env::var_os("NVDRIVER_FIRMWARE_ROOT").expect("set NVDRIVER_FIRMWARE_ROOT");
    std::fs::read(std::path::Path::new(&root).join("nvidia/gb202/gsp/fmc-620.73.04.bin")).unwrap()
}

#[test]
fn boot_args_match_r620_wpr_and_libos_fields() {
    let mut args = [0xff; ARG_BYTES];
    let mut expected = [0; 256];
    expected[..6].copy_from_slice(b"FMC \x00\x01");
    expected[64..68].copy_from_slice(&1u32.to_le_bytes());
    expected[68..72].copy_from_slice(&256u32.to_le_bytes());
    expected[72..80].copy_from_slice(&0x1_1234_5000u64.to_le_bytes());
    expected[92] = 1;
    expected[136..144].copy_from_slice(&0x2_abc0_1000u64.to_le_bytes());
    for (target, wire) in [
        (SysmemDmaTarget::Coherent, 1u32),
        (SysmemDmaTarget::NonCoherent, 2u32),
    ] {
        boot_arguments(&mut args, 0x1_1234_5000, 0x2_abc0_1000, target).unwrap();
        expected[128..132].copy_from_slice(&wire.to_le_bytes());
        assert_eq!(args, expected);
    }
    assert!(boot_arguments(&mut args, 0x3000, 0x3000, SysmemDmaTarget::Coherent).is_err());
}

#[test]
#[ignore = "requires NVIDIA 620.73.04 production firmware"]
fn signed_fmc_cot_uses_only_the_extracted_sections() {
    let bytes = firmware();
    let fmc = FmcImage::parse(&bytes).unwrap();
    assert_eq!(fmc.image, &bytes[580..]);
    let mut packet = [0xff; COT_PACKET_BYTES];
    fmc.boot_packet(&mut packet, 0x1_1234_5000, 0x2_abc0_1000, 0x90_0000)
        .unwrap();
    let mut expected = [0; 868];
    expected[..4].copy_from_slice(&0xc000_0001u32.to_le_bytes());
    expected[4..8].copy_from_slice(&0x1410_de7eu32.to_le_bytes());
    expected[8..10].copy_from_slice(&2u16.to_le_bytes());
    expected[10..12].copy_from_slice(&860u16.to_le_bytes());
    expected[12..20].copy_from_slice(&0x1_1234_5000u64.to_le_bytes());
    expected[32..40].copy_from_slice(&0x92_0000u64.to_le_bytes());
    expected[40..44].copy_from_slice(&0x10_0000u32.to_le_bytes());
    expected[44..92].copy_from_slice(&bytes[336..384]);
    expected[92..189].copy_from_slice(&bytes[480..577]);
    expected[476..572].copy_from_slice(&bytes[384..480]);
    expected[860..868].copy_from_slice(&0x2_abc0_1000u64.to_le_bytes());
    assert_eq!(expected, packet);

    let mut damaged = bytes;
    damaged[580] ^= 0x80;
    assert!(FmcImage::parse(&damaged).is_err());
    assert!(FmcImage::parse(&damaged[..291]).is_err());
}

#[test]
#[ignore = "requires NVIDIA 620.73.04 production firmware"]
fn rm_boot_version_comes_from_the_descriptor_not_the_archive_version() {
    use nv_rs_core::gpu::{
        gsp_boot::GspFirmwareChipFamily::Gb20x, gsp_image::GspFwRelease::V620_73_04,
        gsp_ucode::external_bootloader,
    };
    let root = std::env::var_os("NVDRIVER_FIRMWARE_ROOT").unwrap();
    let mut blob = std::fs::read(
        std::path::Path::new(&root).join("nvidia/gb202/gsp/bootloader-620.73.04.bin"),
    )
    .unwrap();
    assert_eq!(
        external_bootloader(&blob, Gb20x, V620_73_04)
            .unwrap()
            .app_version,
        0
    );
    let desc = u32::from_le_bytes(blob[12..16].try_into().unwrap()) as usize;
    blob[desc + 0x1c..desc + 0x20].copy_from_slice(&0xa1234567_u32.to_le_bytes());
    assert_eq!(
        external_bootloader(&blob, Gb20x, V620_73_04)
            .unwrap()
            .app_version,
        0xa1234567
    );
}

#[derive(Default)]
struct Fsp {
    ready: bool,
    response: bool,
    device_error: u32,
    reply_command: Option<u8>,
    reply_head: u32,
    reply_extra: u32,
    suspend_reads: usize,
    boot_mailbox: std::collections::VecDeque<u32>,
    cpu_control: u32,
    secure_clock_reads: std::collections::VecDeque<(u32, u32)>,
    ctrl: u32,
    reads: usize,
    writes: Vec<(u32, u32)>,
}

impl nv_rs_core::gpu::registers::RegisterIo for Fsp {
    fn read32(&mut self, reg: u32) -> Result<u32, nv_rs_abi::NvStatus> {
        Ok(match reg {
            0x118f58 | 0x118f54 => {
                let (expected, sample) = self.secure_clock_reads.pop_front().unwrap();
                assert_eq!(reg, expected);
                sample
            }
            0xad00bc if self.ready => 0xff,
            0xad00bc | 0x8f2c00 | 0x8f2c04 | 0x14dc => 0,
            0x8f2c80 => self.reply_head,
            0x110040 if self.suspend_reads > 0 => {
                self.suspend_reads -= 1;
                if self.suspend_reads == 0 {
                    0x8000_0000
                } else {
                    0
                }
            }
            0x110040 => self.boot_mailbox.pop_front().unwrap_or(0),
            0x111388 => self.cpu_control,
            0x8f2c84 => self.reply_head + u32::from(self.response) * (16 + self.reply_extra),
            0x8f2ac0 => self.ctrl,
            0x8f2ac4 => {
                let words = [
                    0xc0000001,
                    0x1510de7e,
                    0,
                    self.reply_command.unwrap_or(0x14).into(),
                    self.device_error,
                ];
                let next = words.get(self.reads).copied().unwrap_or(0xabcdef01);
                self.reads += 1;
                self.ctrl += 4;
                next
            }
            0x1100f4 => 1,
            _ => panic!("unexpected MMIO read {reg:x}"),
        })
    }
    fn write32(&mut self, reg: u32, value: u32) -> Result<(), nv_rs_abi::NvStatus> {
        self.writes.push((reg, value));
        match reg {
            0x8f2ac0 => self.ctrl = value,
            0x8f2ac4 => self.ctrl += 4,
            0x8f2c00 => self.response = true,
            0x8f2c80 => self.response = false,
            0x14dc | 0x8f2c04 | 0x8f2c84 | 0x110080 | 0x118df8 | 0x118df4 => (),
            _ => panic!("unexpected MMIO write {reg:x}"),
        }
        Ok(())
    }
}

#[test]
fn gb206_fsp_clock_query_enable_and_cleanup_use_the_firmware_command_response() {
    use nv_rs_core::gpu::gb20x_fsp::{clock_boost_command, ClockBoost};
    for (command, kind, payload) in [
        (ClockBoost::Query, 0x16, 0x20),
        (ClockBoost::Enable, 0x20, 1),
        (ClockBoost::Disable, 0x20, 0),
    ] {
        for code in [0, 0x27] {
            let mut fsp = Fsp {
                reply_command: Some(kind),
                device_error: code,
                reply_extra: 4,
                ..Default::default()
            };
            assert_eq!(clock_boost_command(&mut fsp, command, || {}), Ok(code));
            assert_eq!(
                fsp.writes,
                [
                    (0x8f2ac0, 1 << 24),
                    (0x8f2ac4, 0xc0000001),
                    (0x8f2ac4, (u32::from(kind) << 24) | 0x10de7e),
                    (0x8f2ac4, payload),
                    (0x8f2c04, 8),
                    (0x8f2c00, 0),
                    (0x8f2ac0, 1 << 25),
                    (0x8f2c84, 0),
                    (0x8f2c80, 0),
                ]
            );
            assert_eq!(fsp.reads, 6);
        }
        let mut stale = Fsp {
            reply_command: Some(0x14),
            ..Default::default()
        };
        assert!(clock_boost_command(&mut stale, command, || {}).is_err());
    }
}

#[test]
fn cold_clock_policy_uses_the_matching_pci_function_and_only_zero_disables() {
    use nv_rs_core::gpu::{gv100::load::access::PciAddress, msix::startup_registry_dword};
    let gpu = PciAddress {
        domain: 0,
        bus: 3,
        slot: 0,
        function: 0,
    };
    let key = b"RmBootGspRmWithBoostClocks";
    assert_eq!(startup_registry_dword(b"", b"", gpu, key), None);
    assert_eq!(
        startup_registry_dword(b"rmbootgsprmwithboostclocks=0", b"", gpu, key),
        Some(0)
    );
    let per_device = b"pci=02:00.0;RmBootGspRmWithBoostClocks=99;pci=03:00.0;RMBOOTGSPRMWITHBOOSTCLOCKS=0x2;pci=03:00.1;RmBootGspRmWithBoostClocks=0";
    assert_eq!(
        startup_registry_dword(b"RmBootGspRmWithBoostClocks=0", per_device, gpu, key),
        Some(2)
    );
}

#[test]
fn gb206_cold_boot_sets_wall_clock_offset_from_a_consistent_secure_timer_sample() {
    use nv_rs_core::gpu::timer::init::{set_gb206_system_time, SystemTime};
    let mut fsp = Fsp {
        secure_clock_reads: [
            (0x118f58, 1),
            (0x118f54, u32::MAX),
            (0x118f58, 2), // the low word wrapped
            (0x118f54, 2),
            (0x118f58, 2),
        ]
        .into(),
        ..Default::default()
    };
    let time = SystemTime {
        seconds: 16,
        microseconds: 32,
    };
    assert_eq!(set_gb206_system_time(&mut fsp, time), Ok(0x1_b9ad_1cfe));
    assert!(fsp.secure_clock_reads.is_empty());
    assert_eq!(fsp.writes, [(0x118df8, 1), (0x118df4, 0xb9ad_1cff)]);

    for secure_low in [1_000, 1_001] {
        let time = SystemTime {
            seconds: 0,
            microseconds: 1,
        };
        fsp.secure_clock_reads = [(0x118f58, 0), (0x118f54, secure_low), (0x118f58, 0)].into();
        fsp.writes.clear();
        assert_eq!(
            set_gb206_system_time(&mut fsp, time),
            Err(nv_rs_abi::NvStatus(0x40))
        );
        assert!(fsp.secure_clock_reads.is_empty());
        assert!(fsp.writes.is_empty());
    }
    // A device that never returns a stable high word must not trap this kernel thread.
    fsp.secure_clock_reads.push_back((0x118f58, 0));
    for high in 1..=8 {
        fsp.secure_clock_reads
            .extend([(0x118f54, 0), (0x118f58, high)]);
    }
    assert_eq!(
        set_gb206_system_time(&mut fsp, time),
        Err(nv_rs_abi::NvStatus(0x65))
    );
    assert!(fsp.secure_clock_reads.is_empty());
    assert!(fsp.writes.is_empty());
}

#[test]
fn post_fmc_uses_the_descriptor_app_version_and_requires_an_active_riscv() {
    use nv_rs_core::gpu::gb20x_fsp::publish_boot_version;
    for control in [0x180, 0x10, 0, u32::MAX, 0xbadf_4180] {
        let mut fsp = Fsp {
            cpu_control: control,
            ..Default::default()
        };
        assert_eq!(
            publish_boot_version(&mut fsp, 0x12345678).is_ok(),
            control == 0x180
        );
        assert_eq!(fsp.writes, [(0x110080, 0x12345678)]);
    }
}

#[test]
fn shutdown_waits_for_the_suspend_mailbox_and_a_real_riscv_halt() {
    use nv_rs_core::gpu::gb20x_fsp::wait_for_shutdown;
    let mut fsp = Fsp {
        suspend_reads: 3,
        cpu_control: 1 << 4,
        ..Default::default()
    };
    let mut serviced = 0;
    wait_for_shutdown(
        &mut fsp,
        true,
        || {
            serviced += 1;
            Ok(())
        },
        || {},
    )
    .unwrap();
    assert_eq!(serviced, 2);
    for control in [1, u32::MAX, 0xbadf_4110] {
        fsp.cpu_control = control;
        assert!(
            wait_for_shutdown(&mut fsp, false, || panic!("no suspend request"), || {}).is_err()
        );
    }
}

#[test]
fn cot_write_and_completion_follow_the_fsp_queue_protocol() {
    use nv_rs_core::gpu::gb20x_fsp::{launch, BootState};
    let mut packet = [0x41; COT_PACKET_BYTES];
    packet[860..].copy_from_slice(&0x4000u64.to_le_bytes());
    let mut fsp = Fsp::default();
    let mut state = BootState::Idle;
    assert!(launch(&mut fsp, &packet, 0x4000, &mut state, || {}).is_err());
    assert_eq!(state, BootState::Idle);
    assert!(fsp.writes.is_empty());

    for code in [0, 0x27] {
        let mut fsp = Fsp {
            ready: true,
            device_error: code,
            ..Default::default()
        };
        let mut state = BootState::Idle;
        let outcome = launch(&mut fsp, &packet, 0x4000, &mut state, || {});
        assert_eq!(outcome.is_ok(), code == 0);
        assert_eq!(
            state,
            if code == 0 {
                BootState::Booted
            } else {
                BootState::Rejected(code)
            }
        );
        let mut expected = vec![(0x14dc, 0), (0x8f2ac0, 1 << 24)];
        expected.extend(
            packet
                .as_chunks::<4>()
                .0
                .iter()
                .map(|&w| (0x8f2ac4, u32::from_le_bytes(w))),
        );
        expected.extend([
            (0x8f2c04, 864),
            (0x8f2c00, 0),
            (0x8f2ac0, 1 << 25),
            (0x8f2c84, 0),
            (0x8f2c80, 0),
        ]);
        assert_eq!(fsp.writes, expected);
    }
}

#[test]
fn cot_reply_consumes_the_entire_packet_and_acknowledges_its_head() {
    use nv_rs_core::gpu::gb20x_fsp::{launch, BootState};
    let mut packet = [0; COT_PACKET_BYTES];
    packet[860..].copy_from_slice(&0x4000u64.to_le_bytes());
    let mut fsp = Fsp {
        ready: true,
        reply_head: 0x40,
        reply_extra: 12,
        ..Default::default()
    };
    let mut state = BootState::Idle;
    launch(&mut fsp, &packet, 0x4000, &mut state, || {}).unwrap();
    assert_eq!(fsp.reads, 8);
    assert!(fsp.writes.ends_with(&[(0x8f2c84, 0x40), (0x8f2c80, 0x40)]));
}

#[test]
fn a_mailbox_error_after_lockdown_release_does_not_start_gsp_rm() {
    use nv_rs_core::gpu::gb20x_fsp::{launch, BootState};
    let mut packet = [0; COT_PACKET_BYTES];
    packet[860..].copy_from_slice(&0x4000u64.to_le_bytes());
    let mut fsp = Fsp {
        ready: true,
        boot_mailbox: [0, 0xcb].into(),
        ..Default::default()
    };
    let mut state = BootState::Idle;
    assert_eq!(
        launch(&mut fsp, &packet, 0x4000, &mut state, || {}),
        Err(nv_rs_abi::NvStatus(0x55))
    );
    assert_eq!(state, BootState::Accepted);
    assert!(fsp.boot_mailbox.is_empty());
}
