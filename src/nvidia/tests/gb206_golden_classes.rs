use nv_rs_core::gpu::ga10x_gsp::{
    golden_buffer_vas, golden_child_params, golden_classes_from_device, Error, GOLDEN_BUFFER_IDS,
};
use nv_rs_core::gpu::gsp_rpc::GspAbiVersion;

#[test]
fn gb206_golden_context_maps_the_stock_buffer_sizes_without_aliases() {
    // FIFO and GR resource queries agree on these values on the RTX 5060 Ti.
    let mut sizes = [0; 12];
    let mut align = [0; 26];
    for (id, engine, bytes, alignment) in [
        (0, 0, 0x359000, 4096),
        (2, 0x10, 36864, 4096),
        (3, 0x11, 12288, 256),
        (4, 0x12, 131072, 256),
        (5, 0x13, 52789248, 4096),
        (6, 0x14, 524288, 256),
        (9, 0x17, 65536, 4096),
        (10, 0x18, 524288, 4096),
        (11, 0x18, 524288, 4096),
    ] {
        sizes[id] = bytes;
        align[engine] = alignment;
    }
    let va = golden_buffer_vas(GspAbiVersion::R620, sizes[0], sizes[2], &sizes, &align).unwrap();
    assert_eq!(va[7], 0);
    for (i, &id) in GOLDEN_BUFFER_IDS
        .iter()
        .enumerate()
        .filter(|&(i, _)| i != 7)
    {
        let end = va[i] + sizes[usize::from(id)].next_multiple_of(4096);
        assert!(va[i] >= 0x1_2000_0000 && va[i].is_multiple_of(4096));
        for (j, &next_id) in GOLDEN_BUFFER_IDS
            .iter()
            .enumerate()
            .skip(i + 1)
            .filter(|&(j, _)| j != 7)
        {
            let next_end = va[j] + sizes[usize::from(next_id)].next_multiple_of(4096);
            assert!(
                end <= va[j] || next_end <= va[i],
                "buffers {id} and {next_id} overlap by {:#x} bytes",
                end.min(next_end) - va[i].max(va[j])
            );
        }
    }
    assert_eq!(
        va[4] % 0x4000000,
        0,
        "attribute buffer needs size-based alignment"
    );
    let legacy = golden_buffer_vas(GspAbiVersion::R580, 0x196000, 0x5000, &sizes, &align).unwrap();
    assert_eq!((legacy[0], legacy[4]), (0x1_2002_0000, 0x1_2100_0000));
}

#[test]
fn r620_golden_ranges_skip_absent_buffers_and_reject_invalid_geometry() {
    let abi = GspAbiVersion::R620;
    let sizes = [0; 12];
    let mut align = [0; 26];
    let va = golden_buffer_vas(abi, 1, 0, &sizes, &align).unwrap();
    assert!(va[0] > 0 && va[1..].iter().all(|&addr| addr == 0));
    assert_eq!(
        golden_buffer_vas(abi, u64::MAX, 0, &sizes, &align),
        Err(Error::BadLayout)
    );
    align[0] = 0x3000;
    assert_eq!(
        golden_buffer_vas(abi, 4096, 0, &sizes, &align),
        Err(Error::BadLayout)
    );
}

#[test]
fn golden_device_and_vas_match_r620_internal_client_allocations() {
    let client = 0xc1e0_f001u32;
    for (class, size, word) in [(0x80, 56, client), (0x2080, 4, 0), (0x90f1, 56, 1 << 13)] {
        for abi in [GspAbiVersion::R620, GspAbiVersion::R580] {
            let mut storage = [0x55; 64];
            let mut expected = [0u8; 56];
            if abi == GspAbiVersion::R620 && size >= 8 {
                expected[4..8].copy_from_slice(&word.to_le_bytes());
            }
            let packet = golden_child_params(abi, client, class, &mut storage).unwrap();
            assert_eq!(packet, &expected[..size], "{abi:?} class {class:#x}");
            assert!(storage[size..].iter().all(|&b| b == 0x55));
        }
    }
}

fn class_list(classes: &[u32]) -> [u8; 804] {
    let mut params = [0; 804];
    params[..4].copy_from_slice(&(classes.len() as u32).to_le_bytes());
    for (word, class) in params[4..].as_chunks_mut::<4>().0.iter_mut().zip(classes) {
        word.copy_from_slice(&class.to_le_bytes());
    }
    params
}

#[test]
fn gb206_golden_channel_uses_highest_fifo_and_last_matching_gr_class() {
    // Engine classes in the order reported by device control 0x800292 on an RTX 5060 Ti.
    let device = class_list(&[
        0x906f, 0xc56f, 0xce97, 0xc96f, 0xca6f, 0xcec0, 0xcab5, 0xc86f, 0xc46f, 0xc36f,
    ]);
    assert_eq!(
        golden_classes_from_device(&device, 0xb),
        Ok((0xca6f, 0xce97))
    );
    assert_eq!(
        golden_classes_from_device(&device, 0x3),
        Ok((0xca6f, 0xcec0))
    );

    let older_first = class_list(&[0xce97, 0xca6f, 0xc96f, 0xc797]);
    assert_eq!(
        golden_classes_from_device(&older_first, 0xf),
        Ok((0xca6f, 0xc797))
    );
}

#[test]
fn golden_channel_requires_both_classes_and_a_valid_reported_count() {
    for classes in [&[0x1ca6f, 0xce97][..], &[0xca6f, 0xcab5], &[0xca6f, 0xcec0]] {
        assert_eq!(
            golden_classes_from_device(&class_list(classes), 0xb),
            Err(Error::NotFound)
        );
    }
    let mut data = class_list(&[0xca6f, 0xce97]);
    data[..4].copy_from_slice(&201u32.to_le_bytes());
    assert_eq!(
        golden_classes_from_device(&data, 0xb),
        Err(Error::BadLayout)
    );
    assert_eq!(
        golden_classes_from_device(&data[..3], 0xb),
        Err(Error::Truncated)
    );
}
