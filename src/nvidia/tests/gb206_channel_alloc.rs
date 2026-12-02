use nv_rs_core::rmapi::{
    channel_params::{ChannelBacking, ChannelLayout},
    client::set_driver_version_override,
    escape::RM_ALLOC,
    node::{Call, ControlNode, Step},
    server::{Alloc, Caller, NoObjects, Server},
    status,
};

#[test]
fn native_channel_with_zero_param_size_copies_the_installed_userspace_struct() {
    let node = ControlNode::<4, 16>::new();
    let call = Call {
        caller: Caller {
            owner: 1,
            pid: 2,
            admin: false,
            gpu_access: 1,
            pinned: false,
        },
        escape: RM_ALLOC,
        control_node: true,
    };
    let mut top = [0u8; 48];
    top[12..16].copy_from_slice(&0xc96fu32.to_le_bytes());
    for (version, len) in [
        (b"615.71.09".as_slice(), 376),
        (b"620.73.04", 376),
        (b"580.178.04", 368),
        (b"615.99.99", 368),
        (b"", 368),
    ] {
        set_driver_version_override(version);
        top[16..24].copy_from_slice(&0x1234_0000u64.to_le_bytes());
        assert_eq!(
            node.prepare(&call, &mut top),
            Step::Copy {
                address: 0x1234_0000,
                len
            }
        );
        let mut req = Alloc {
            root: 123,
            parent: 456,
            new: 789,
            class: 0xc96f,
            flags: 0,
        };
        let mut server = Server::<4, 16>::new();
        assert_eq!(
            server.alloc(
                &call.caller,
                &mut req,
                true,
                &mut vec![0; len],
                &mut NoObjects
            ),
            status::INVALID_OBJECT_HANDLE
        );
        assert_eq!(
            server.alloc(
                &call.caller,
                &mut req,
                true,
                &mut vec![0; len - 1],
                &mut NoObjects
            ),
            status::INVALID_ARGUMENT
        );
        top[16..24].fill(0);
        assert_eq!(
            node.prepare(&call, &mut top),
            Step::Copy { address: 0, len: 0 }
        );
    }
    set_driver_version_override(b"");
}

#[test]
fn gsp_packets_match_both_vendor_headers_and_exclude_user_owned_descriptors() {
    use nv_rs_core::gpu::ga10x_gsp::{rd32, rd64, wr32, wr64};
    use ChannelLayout::{R580, R615};
    // sizeof and offsetof from the R580, R615.71.09 and R620.73.04 alloc_channel.h.
    for (user, userd, offsets) in [(R580, 0x20, 0x40), (R615, 0x24, 0x48)] {
        let mut request = vec![0xcc; user.bytes()];
        wr32(&mut request, 0, 0xface).unwrap();
        if user == R615 {
            wr32(&mut request, 0x20, 0x1122_3344).unwrap();
        }
        for i in 0..8 {
            wr32(&mut request, userd + 4 * i, 0x8000 + i as u32).unwrap();
            wr64(&mut request, offsets + 8 * i, 0x1_0000_0044 + i as u64).unwrap();
        }
        wr32(&mut request, offsets + 0x40, 10).unwrap();
        wr32(&mut request, offsets + 0x48, 1).unwrap();
        wr32(&mut request, offsets + 0x4c, 17).unwrap();
        for (wire, wh, wo, inst) in [(R580, 0x20, 0x40, 0x90), (R615, 0x24, 0x48, 0x98)] {
            let mut dst = vec![0xa5; wire.bytes()];
            wire.copy_public(&mut dst, user, &request).unwrap();
            assert_eq!(rd32(&dst, 0), Ok(0xface));
            assert_eq!(rd32(&dst, 4), Ok(0)); // hObjectBuffer is unused by the physical RM
            if wire == R615 {
                assert_eq!(rd32(&dst, 0x20), Ok(0));
                assert_eq!(rd32(&dst, 0x44), Ok(0));
            }
            for i in 0..8 {
                assert_eq!(rd32(&dst, wh + i * 4), Ok(0x8000 + i as u32));
                assert_eq!(rd64(&dst, wo + i * 8), Ok(0x1_0000_0044 + i as u64));
            }
            assert_eq!(rd32(&dst, wo + 0x40), Ok(10));
            assert_eq!(rd32(&dst, wo + 0x44), Ok(0)); // cid comes from the kernel
            assert_eq!(rd32(&dst, wo + 0x48), Ok(1));
            assert_eq!(rd32(&dst, wo + 0x4c), Ok(17));
            assert!(dst[inst..].iter().all(|&x| x == 0));
            let backing = ChannelBacking {
                instance: 0x10000,
                userd: 0x5500,
                method: 0x4600,
                method_size: 0x780,
                error: 0x9200,
                group: 0x4343,
                internal_flags: 0x1d,
                pid: 123,
            };
            wire.put_backing(&mut dst, &backing).unwrap();
            for (off, base, size, aperture, cache) in [
                (inst, 0x10000, 0x1000, 2, 1),
                (inst + 0x18, 0x5500, 0x200, 2, 1),
                (inst + 0x30, 0x10000, 0x200, 2, 1),
                (inst + 0x48, 0x4600, 0x780, 1, 0),
                (inst + 0x68, 0x9200, 0x1000, 1, 0),
            ] {
                assert_eq!(rd64(&dst, off), Ok(base));
                assert_eq!(rd64(&dst, off + 8), Ok(size));
                assert_eq!(rd32(&dst, off + 16), Ok(aperture));
                assert_eq!(rd32(&dst, off + 20), Ok(cache));
            }
            assert_eq!(rd32(&dst, inst + 0x60), Ok(0x4343));
            assert_eq!(rd32(&dst, inst + 0x64), Ok(0x1d));
            assert_eq!(rd32(&dst, inst + 0x98), Ok(123));
            assert!(wire
                .copy_public(&mut dst[..inst - 1], user, &request)
                .is_err());
            assert!(wire.copy_public(&mut dst, user, &request[..0x80]).is_err());
        }
    }
}
