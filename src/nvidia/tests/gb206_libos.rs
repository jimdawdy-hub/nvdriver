use nv_rs_core::gpu::ga10x_gsp::write_gb20x_libos_args;

#[test]
fn gb206_rmargs_publish_optional_state_monitor_without_overwriting_ucode_address() {
    use nv_rs_core::gpu::gsp_msgq_v2::{write_rm_args, write_rm_state_monitor};
    let mut args = [0xff; 200];
    write_rm_args(&mut args, 0x100000, 1, true, 0x200000, 0x3587400).unwrap();
    let original = args;
    for (addr, size) in [(Some(0x1_3456_7000u64), 4096u64), (None, 0)] {
        let mut expected = original;
        expected[136..144].copy_from_slice(&addr.unwrap_or(0).to_le_bytes());
        expected[144..152].copy_from_slice(&size.to_le_bytes());
        write_rm_state_monitor(&mut args, addr).unwrap();
        assert_eq!(args, expected);
    }
    assert!(write_rm_state_monitor(&mut args, Some(0x1234)).is_err());
    assert_eq!(args, original);
    assert!(write_rm_state_monitor(&mut args[..151], Some(0x1000)).is_err());
    assert_eq!(args, original);
}

#[test]
fn gb206_release_firmware_receives_the_libos3_logs_and_rmargs_in_order() {
    let logs = [
        0x10000, 0x30000, 0x50000, 0x70000, 0x90000, 0xb0000, 0xd0000, 0xf0000,
    ];
    let rmargs = 0x1_0020_0000;
    let oom = 0x2_0030_0000;
    let ids: [&[u8]; 10] = [
        b"LOGINIT", b"LOGINTR", b"LOGRM", b"LOGMNOC", b"LOGDBG", b"LOGROOT", b"LOGRMON",
        b"LOGKRNL", b"RMARGS", b"OOMRPT",
    ];
    let sizes: [u64; 10] = [
        65536, 65536, 65536, 65536, 65536, 4096, 4096, 65536, 4096, 16384,
    ];
    let mut expected = [0; 4096];
    for (idx, addr) in logs.iter().chain([&rmargs, &oom]).enumerate() {
        let row = &mut expected[idx * 32..][..32];
        for (dst, byte) in row.iter_mut().zip(ids[idx].iter().rev()) {
            *dst = *byte;
        }
        row[8..16].copy_from_slice(&u64::to_le_bytes(*addr));
        row[16..24].copy_from_slice(&sizes[idx].to_le_bytes());
        row[24..26].copy_from_slice(&[1, 1]);
    }
    let mut args = [0xff; 4096];
    write_gb20x_libos_args(&mut args, &logs, rmargs, Some(oom)).unwrap();
    assert_eq!(args, expected);
    write_gb20x_libos_args(&mut args, &logs, rmargs, None).unwrap();
    expected[9 * 32..].fill(0);
    assert_eq!(args, expected);
}
