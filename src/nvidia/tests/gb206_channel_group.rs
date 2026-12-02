use nv_rs_core::rmapi::{
    channel_params::{allocation_parameter_size, ChannelLayout},
    client::set_driver_version_override,
};

#[test]
fn native_group_and_share_copy_the_installed_userspace_size() {
    for (version, group, share) in [
        (b"615.71.09".as_slice(), 28, 12),
        (b"620.73.04", 32, 16),
        (b"580.178.04", 20, 12),
        (b"", 20, 12),
    ] {
        set_driver_version_override(version);
        assert_eq!(allocation_parameter_size(0xa06c, true), Ok(group));
        assert_eq!(allocation_parameter_size(0x9067, true), Ok(share));
        assert!(allocation_parameter_size(0xa06c, false).is_err());
        assert!(allocation_parameter_size(0x9067, false).is_err());
    }
    set_driver_version_override(b"");
}

#[test]
fn group_and_context_share_rpc_keep_the_public_fields_at_each_firmware_size() {
    use nv_rs_core::gpu::gsp_rpc::GspAbiVersion;
    for (release, group_bytes, share_bytes) in
        [(GspAbiVersion::R580, 20, 12), (GspAbiVersion::R620, 32, 16)]
    {
        let wire = ChannelLayout::for_firmware(release);
        assert_eq!(
            (wire.group_bytes(), wire.share_bytes()),
            (group_bytes, share_bytes)
        );
        for src_bytes in [20, 28, 32] {
            let mut src = vec![0x99; src_bytes];
            for (i, byte) in src[..16].iter_mut().enumerate() {
                *byte = 0x23 + i as u8;
            }
            let mut rpc = vec![0xee; group_bytes];
            wire.copy_group(&mut rpc, &src).unwrap();
            assert_eq!(&rpc[..16], &src[..16]);
            assert!(rpc[16..].iter().all(|&v| v == 0));
            assert!(wire.copy_group(&mut rpc[..group_bytes - 1], &src).is_err());
        }
        for src_bytes in [12, 16] {
            let mut src = vec![0x99; src_bytes];
            for (i, byte) in src[..12].iter_mut().enumerate() {
                *byte = 0x45 + i as u8;
            }
            let mut rpc = vec![0xee; share_bytes];
            wire.copy_share(&mut rpc, &src).unwrap();
            assert_eq!(&rpc[..12], &src[..12]);
            assert!(rpc[12..].iter().all(|&v| v == 0));
            assert!(wire.copy_share(&mut rpc, &src[..11]).is_err());
        }
    }
}
