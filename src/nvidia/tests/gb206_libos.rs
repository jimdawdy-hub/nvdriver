use nv_rs_core::gpu::ga10x_gsp::write_gb20x_libos_args;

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
