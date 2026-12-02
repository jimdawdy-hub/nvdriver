use nv_rs_core::gpu::ga10x_gsp::write_gb20x_libos_args;

#[test]
fn gb206_oom_heap_sizes_require_a_published_release_report() {
    use nv_rs_core::gpu::ga10x_gsp::gb20x_oom_heap_sizes;
    let mut report = [0u8; 56];
    report[..8].copy_from_slice(&0xc0ff_ee00_0000_7903u64.to_le_bytes());
    report[8..12].copy_from_slice(&1u32.to_le_bytes());
    for (i, value) in [12345u64, 262144, 32768, 8192].iter().enumerate() {
        report[24 + 8 * i..32 + 8 * i].copy_from_slice(&value.to_le_bytes());
    }
    for state in [0, 1, 3] {
        report[16] = state;
        assert_eq!(gb20x_oom_heap_sizes(&report), None);
    }
    report[16] = 2;
    assert_eq!(
        gb20x_oom_heap_sizes(&report),
        Some([12345, 262144, 32768, 8192])
    );
    assert_eq!(gb20x_oom_heap_sizes(&report[..55]), None);
    report[8] = 2;
    assert_eq!(gb20x_oom_heap_sizes(&report), None);
    report[8] = 1;
    report[0] ^= 1;
    assert_eq!(gb20x_oom_heap_sizes(&report), None);
}

#[test]
fn gb206_last_log_site_reads_one_metadata_word_and_confirms_the_producer_cursor() {
    use nv_rs_core::gpu::ga10x_gsp::gb20x_last_log_site;
    // The real boot-2 LOGKRNL ended at word 47, a six-word entry for site 0x2120.
    let check = |put, packed, after| {
        gb20x_last_log_site(put, 64, 1, |off| match off {
            0 => Some(after),
            32 => Some(packed), // (47 - 2) % 7 + 1, past six complete ring laps
            _ => None,
        })
    };
    let valid = 0x0106_0000_0000_2120;
    assert_eq!(check(47, valid, 47), Some(0x2120));
    assert_eq!(check(47, valid, 48), None);
    for word in [
        0x0306_0000_0000_2120,
        0x0101_0000_0000_2120,
        0x0108_0000_0000_2120,
        0x0106_ffff_0000_2120,
    ] {
        assert_eq!(check(47, word, 47), None);
    }
    assert_eq!(
        gb20x_last_log_site(2, 64, 1, |i| Some(if i == 0 { 2 } else { valid })),
        None
    );
    assert_eq!(gb20x_last_log_site(0, 64, 1, |_| panic!()), None);
    assert_eq!(gb20x_last_log_site(47, 8, 1, |_| panic!()), None);
    assert_eq!(gb20x_last_log_site(47, 64, 1, |_| None), None);
}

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
