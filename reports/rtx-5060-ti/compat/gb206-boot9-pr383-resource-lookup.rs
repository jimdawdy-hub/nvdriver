#[test]
fn vm104_resource_lookup() {
    use std::hint::black_box;
    use std::time::Instant;

    for count in [32u32, 256] {
        let mut server = std::boxed::Box::new(Server::<4, 520>::new());
        let mut objects = AnyClass { destroyed: Vec::new() };
        let root = client(&mut server, &mut objects);
        assert_eq!(child(&mut server, &mut objects, root, root, 0x100, 0x80), status::OK);
        for handle in 0x10000..0x10000 + count {
            assert_eq!(child(&mut server, &mut objects, root, 0x100, handle, 0x40), status::OK);
            assert_eq!(server.object(root, handle).unwrap().handle, handle);
        }
        for handle in (0x10000..0x10000 + count).step_by(2) {
            assert_eq!(server.free(&CALLER, root, handle, &mut objects).status, status::OK);
            assert!(server.object(root, handle).is_none());
            assert_eq!(child(&mut server, &mut objects, root, 0x100, handle, 0x40), status::OK);
        }
        let probes = 262144u32;
        let mut hits = 0;
        let start = Instant::now();
        for i in 0..probes {
            let slot = i.wrapping_mul(97) % count;
            let key = 0x10000 + slot + if (i / count) & 1 == 0 { 0 } else { count };
            if let Some(found) = black_box(&*server).object(root, black_box(key)) {
                assert_eq!(found.handle, key);
                hits += 1;
            }
        }
        let elapsed = start.elapsed();
        assert_eq!(hits, probes / 2);
        std::println!("VM104_LOOKUP {count} {probes} {hits} {}", elapsed.as_nanos());
    }
}
