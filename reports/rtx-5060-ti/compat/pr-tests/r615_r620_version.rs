#[test]
fn vm104_r615_and_r620_clients_keep_their_reported_versions() {
    let mut node: ControlNode<0, 0> = ControlNode::new();
    node.configure_version_for_test(false, true, b"620.73.04");
    let clients = [
        (0x1001, 0xc100_0001, &b"615.71.09"[..]),
        (0x1002, 0xc200_0001, &b"620.73.04"[..]),
    ];
    for (owner, client, version) in clients {
        let (rc, info) = run_version_ioctl(&mut node, owner, true, 0, version);
        assert_eq!((rc, info.reply), (0, 1));
        assert_eq!(read_cstr(&info.version_string), version);
        alloc_root(&mut node, owner, client);
    }
    for (owner, client, version) in clients {
        let (rc, info) = run_version_ioctl(&mut node, owner, true, u32::from(b'2'), b"");
        assert_eq!((rc, info.reply), (0, 1));
        assert_eq!(read_cstr(&info.version_string), version);
        assert_eq!(read_cstr(&query_build_version_v1(&mut node, owner, client)), version);
        assert_eq!(read_cstr(&query_build_version_v2(&mut node, owner, client)[..256]), version);
    }
}
