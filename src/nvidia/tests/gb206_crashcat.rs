use nv_rs_core::gpu::crashcat::{decode_crashcat_packet, CrashCatCause};

#[derive(Default)]
struct GroupA {
    wfl0: u32,
    address: u64,
    reads: Vec<u32>,
    writes: Vec<(u32, u32)>,
}

impl nv_rs_core::gpu::registers::RegisterIo for GroupA {
    fn read32(&mut self, address: u32) -> Result<u32, nv_rs_abi::NvStatus> {
        self.reads.push(address);
        Ok(match address {
            0x110094 => self.wfl0,
            0x110040 => self.address as u32,
            0x110044 => (self.address >> 32) as u32,
            _ => panic!("unexpected read {address:#x}"),
        })
    }
    fn write32(&mut self, address: u32, value: u32) -> Result<(), nv_rs_abi::NvStatus> {
        self.writes.push((address, value));
        Ok(())
    }
}

#[test]
fn releases_only_the_owned_production_queue_in_nvidia_order() {
    use nv_rs_core::gpu::crashcat::accept_gb206_group_a;
    let dma = 0x1_31d1_2000;
    let mut regs = GroupA {
        wfl0: 0x11dead,
        address: dma | 0xc8,
        ..GroupA::default()
    };
    assert_eq!(accept_gb206_group_a(&mut regs, dma), Ok(true));
    assert_eq!(regs.reads, [0x110094, 0x110044, 0x110040]);
    assert_eq!(
        regs.writes,
        [(0x110044, 0), (0x110040, 0), (0x110094, 0x1dead)]
    );
    for other in [(dma ^ 0x1000) | 0xc8, dma | 0xc9, dma | 0x48, dma | 0xe8] {
        regs.writes.clear();
        regs.address = other;
        assert!(accept_gb206_group_a(&mut regs, dma).is_err());
        assert!(regs.writes.is_empty());
    }
    regs.wfl0 = 0x21dead;
    assert_eq!(accept_gb206_group_a(&mut regs, dma), Ok(false));
    assert!(regs.writes.is_empty());
}

#[test]
fn packet_lengths_and_types_follow_the_r620_header() {
    use nv_rs_core::gpu::crashcat::v1_packet;

    let mut buffer = [0; 1032];
    for (header, kind, size) in [
        (0x0001_0181_deadu64, 1, 64),
        (0x0002_0781_dead, 2, 256),
        (0x0003_0011_dead, 3, 1032),
        (0x0004_0001_dead, 4, 16),
    ] {
        buffer[..8].copy_from_slice(&header.to_le_bytes());
        assert_eq!(v1_packet(&buffer[..size]), Ok((kind, size)));
        assert!(v1_packet(&buffer[..size - 1]).is_err());
    }
    buffer[..8].copy_from_slice(&0xfff1_deadu64.to_le_bytes());
    assert!(v1_packet(&buffer).is_err());
    assert!(v1_packet(&buffer[..7]).is_err());
}

#[test]
fn signed_libos3_report_uses_the_r620_packet_header_and_fields() {
    let words = [
        0x0181_deadu64,
        0x4c49_424f_5333_2e31,
        0x0003_0000,
        0,
        0x0203_0001,
        (11 << 32) | 0x32,
        0x0100_2fd0,
        0x55,
    ];
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let report = decode_crashcat_packet(&bytes).expect("64-byte NvCrashCatReport_V1");
    assert_eq!(report.cause, CrashCatCause::Panic);
    assert_eq!(report.partition_id, 1);
    assert_eq!(report.task_id, 2);
    assert_eq!(report.faulting_pc, 0x0100_2fd0);
    assert_eq!(report.trap_cause, 11);
    assert_eq!(report.trap_val, 0x55);
    assert!(decode_crashcat_packet(&bytes[..63]).is_err());
    let mut malformed = bytes;
    malformed[8] ^= 1;
    assert!(decode_crashcat_packet(&malformed).is_err());
}
