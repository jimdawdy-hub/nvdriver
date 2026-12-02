use nv_rs_core::rmapi::{
    control_layout::{firmware_layout, R615Layout},
    server::{control_size_matches, gsp_control_info},
    status,
};

#[test]
fn copy_engine_topology_uses_the_export_of_the_bound_release() {
    let query = 0x2080_2a0c;
    let newer = gsp_control_info(0x2080, query, true).unwrap();
    assert_eq!(
        (newer.flags, newer.access_right, newer.param_size),
        (0x149, 0, 12)
    );
    assert_eq!(gsp_control_info(0x2080, query, false).unwrap().flags, 0x145);
    assert!(gsp_control_info(0x80, query, true).is_none());
    let update = gsp_control_info(0x2080, 0x2080_2a0d, true).unwrap();
    assert_eq!((update.flags, update.access_right), (0x4, 0));
}

#[test]
fn both_control_planners_accept_only_released_discovery_sizes() {
    for (cmd, old, user, firmware) in [
        (0x2080_012f, 1464, 1664, 1824),
        (0x2080_0102, 564, 580, 588),
        (0x2080_01a3, 56, 320, 320),
        (0x2080_3002, 13344, 13864, 27704),
        (0x0080_1110, 488, 528, 528),
        (0x2080_1228, 488, 528, 528),
    ] {
        for size in [old, user, firmware] {
            assert!(control_size_matches(cmd, size), "{cmd:#x}, {size}");
        }
        assert!(!control_size_matches(cmd, user + 1), "{cmd:#x}");
        assert!(firmware_layout(cmd, firmware as usize).is_none());
    }
}

#[test]
fn ecc_moves_flags_and_route_after_the_new_firmware_units() {
    let layout = firmware_layout(0x2080_012f, 1664).unwrap();
    let mut user = vec![0x31; 1664];
    user[1640..].fill(0xea);
    let mut firmware = vec![0xd2; layout.firmware_size()];
    layout.encode(&user, &mut firmware).unwrap();
    assert_eq!(&firmware[..1640], &user[..1640]);
    assert_eq!(&firmware[1640..1800], &[0; 160]);
    assert_eq!(&firmware[1800..], &user[1640..]);
    firmware[1639] = 0x82;
    firmware[1804] = 0x48;
    layout.decode(&firmware, &mut user).unwrap();
    assert_eq!((user[1639], user[1644]), (0x82, 0x48));
}

#[test]
fn gpu_info_leaves_space_for_the_new_selector_and_checks_the_callers_capacity() {
    let layout = firmware_layout(0x2080_0102, 580).unwrap();
    let mut user = vec![0x57; 580];
    let mut firmware = vec![0xe3; layout.firmware_size()];
    user[..4].copy_from_slice(&72u32.to_le_bytes());
    layout.encode(&user, &mut firmware).unwrap();
    assert_eq!(&firmware[..580], &user);
    assert_eq!(&firmware[580..], &[0; 8]);
    firmware[579] = 0xbb;
    layout.decode(&firmware, &mut user).unwrap();
    assert_eq!(user[579], 0xbb);
    user[..4].copy_from_slice(&73u32.to_le_bytes());
    assert_eq!(
        layout.encode(&user, &mut firmware),
        Err(status::INVALID_ARGUMENT)
    );
}

#[test]
fn nvlink_preserves_low_links_and_the_power_mask_without_hiding_unrepresentable_links() {
    let layout = R615Layout::Nvlink;
    let mut user = vec![0; 13864];
    let mut firmware = vec![0x11; layout.firmware_size()];
    user[24] = 1;
    layout.encode(&user, &mut firmware).unwrap();
    assert_eq!((firmware[32], firmware[34]), (1, 0));
    firmware[8] = 2;
    firmware[23] = 0x44;
    firmware[40 + 63 * 216] = 0x72;
    firmware[27695] = 0x81;
    layout.decode(&firmware, &mut user).unwrap();
    assert_eq!(
        (user[8], user[23], user[32 + 63 * 216], user[13863]),
        (1, 0x44, 0x72, 0x81)
    );
    firmware[24] = 1;
    let before = user.clone();
    assert_eq!(
        layout.decode(&firmware, &mut user),
        Err(status::NOT_SUPPORTED)
    );
    assert_eq!(user, before);
    assert!(layout.encode(&user[..100], &mut firmware).is_err());
}

#[test]
fn accepts_captured_sizes_for_the_complete_native_cuda_workload() {
    let oracle = include_str!("../../../captures/golden/controls-r615-gb206.tsv");
    let mut calls = 0;
    for record in oracle.lines().filter(|s| !s.starts_with('#')) {
        let mut fields = record.split('\t');
        let cmd = u32::from_str_radix(fields.next().unwrap().trim_start_matches("0x"), 16).unwrap();
        let bytes: u32 = fields.next().unwrap().parse().unwrap();
        let _status = fields.next().unwrap();
        calls += fields.next().unwrap().parse::<usize>().unwrap();
        assert!(control_size_matches(cmd, bytes), "{cmd:#x}, {bytes}");
    }
    assert_eq!(calls, 169);
}
