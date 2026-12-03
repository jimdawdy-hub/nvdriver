use nv_rs_core::rmapi::{
    memory::{Backing, Extent, Object, PARAMS, Table, VideoRegion},
    status,
};

const MIB: u64 = 1 << 20;

fn request(physicality: u32) -> [u8; PARAMS] {
    let mut block = [0; PARAMS];
    block[0..4].copy_from_slice(&0xc1d0_0001u32.to_le_bytes());
    block[24..28].copy_from_slice(&(physicality << 27).to_le_bytes());
    block[64..72].copy_from_slice(&(10 * MIB).to_le_bytes());
    block
}

#[test]
fn ten_mib_with_twelve_free_but_only_eight_contiguous() {
    let mut memory: Table = Table::new();
    let region = VideoRegion { base: 0, last: 16 * MIB - 1 };
    memory.insert(Object {
        client: 1,
        handle: 1,
        gpu: 7,
        size: 4 * MIB,
        backing: Backing::Video {
            offset: 4 * MIB,
            bytes: 4 * MIB,
            page: 2 * MIB,
            pte_kind: 0,
            // PR #294 adds this field to the same contiguous test object.
            #[cfg(vm104_scatter_field)]
            scatter_id: 0,
        },
        p2p: 0,
        duped: false,
    }).unwrap();
    assert_eq!(memory.video_heap_stats(7, Extent { base: region.base, last: region.last }),
               Ok((4 * MIB, 8 * MIB)));
    assert_eq!(memory.video_alloc(7, &mut request(2), &region), Err(status::NO_MEMORY));
    let granted = memory.video_alloc(7, &mut request(3), &region);
    assert_eq!(granted.map(|allocation| allocation.size), Ok(10 * MIB));
}
