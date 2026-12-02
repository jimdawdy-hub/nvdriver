use nv_rs_core::{
    gpu::{
        ga10x_gsp::{fill_gr_info, gr_static_info_bytes, Error, R620_GR_INFO_COUNT},
        gsp_rpc::GspAbiVersion,
    },
    rmapi::node::ControlNode,
};

#[test]
fn r615_gr_info_reads_the_reported_63_element_array() {
    let mut top = [0u8; 32];
    let mut params = [0u8; 32];
    for (cmd, len) in [(0x2080_1201u32, 32), (0x0080_1104, 16)] {
        top[8..12].copy_from_slice(&cmd.to_le_bytes());
        let p = &mut params[..len];
        p[8..16].copy_from_slice(&0x1234_5678u64.to_le_bytes());
        for (requested, expected) in [
            (1u32, 1),
            (58, 58),
            (59, 59),
            (63, 63),
            (64, 63),
            (u32::MAX, 63),
        ] {
            p[..4].copy_from_slice(&requested.to_le_bytes());
            let copied = ControlNode::<4, 16>::nested_plan(&top, p).unwrap();
            assert_eq!(
                (copied.input, copied.output, copied.len),
                (0x1234_5678, 0x1234_5678, expected * 8)
            );
        }
        p[8..16].fill(0);
        assert!(ControlNode::<4, 16>::nested_plan(&top, p).is_none());
    }
}

#[test]
fn gr0_uses_the_data_word_of_the_requested_firmware_slot() {
    assert_eq!(gr_static_info_bytes(GspAbiVersion::R580), 3712);
    assert_eq!(gr_static_info_bytes(GspAbiVersion::R620), 4032);
    let mut table = [0u8; R620_GR_INFO_COUNT * 8];
    for (i, slot) in table.as_chunks_mut::<8>().0.iter_mut().enumerate() {
        slot[..4].copy_from_slice(&(!i as u32).to_le_bytes());
        slot[4..].copy_from_slice(&(0xa50000 + i as u32).to_le_bytes());
    }
    let mut entries = [0x5au8; 24];
    for (slot, index) in entries
        .as_chunks_mut::<8>()
        .0
        .iter_mut()
        .zip([62u32, 0, 62])
    {
        slot[..4].copy_from_slice(&index.to_le_bytes());
    }
    assert_eq!(fill_gr_info(&table, 3, &mut entries), Ok(()));
    for (slot, index) in entries.as_chunks::<8>().0.iter().zip([62u32, 0, 62]) {
        assert_eq!(&slot[..4], &index.to_le_bytes());
        assert_eq!(&slot[4..], &(0xa50000 + index).to_le_bytes());
    }
    entries[..4].copy_from_slice(&63u32.to_le_bytes());
    assert_eq!(fill_gr_info(&table, 3, &mut entries), Err(Error::BadLayout));
    assert_eq!(fill_gr_info(&table, 0, &mut []), Err(Error::BadLayout));
    assert_eq!(
        fill_gr_info(&table, 64, &mut [0; 512]),
        Err(Error::BadLayout)
    );
    assert!(fill_gr_info(&table[..496], 1, &mut entries).is_err());
    assert!(fill_gr_info(&table, 3, &mut entries[..23]).is_err());
}
