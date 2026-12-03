#[test]
fn vm104_valid_set_range_group_on_256_kib() {
    fn run(file: &mut File<32, 4>, mock: &mut Mock, cmd: u32, block: &mut [u8]) -> u32 {
        assert_eq!(
            file.ioctl(&ENV, mock, cmd, block, MmTarget::NotUvm)
                .unwrap(),
            0
        );
        let off = ioctl::route_of(cmd).unwrap().status;
        u32::from_le_bytes(block[off..off + 4].try_into().unwrap())
    }

    let mut mock = Mock::default();
    let mut file = File::<32, 4>::open();
    let mut init = vec![0u8; 0x10];
    assert_eq!(
        run(&mut file, &mut mock, ioctl::UVM_INITIALIZE, &mut init),
        0
    );

    // Register GPU A + VA space and mmap a 256 KiB managed VMA at 0x5000_0000.
    let mut reg = vec![0u8; 0x28];
    reg[0..16].copy_from_slice(&UUID_A);
    assert_eq!(
        run(&mut file, &mut mock, ioctl::UVM_REGISTER_GPU, &mut reg),
        0
    );
    let mut vas = vec![0u8; 0x20];
    vas[0..16].copy_from_slice(&UUID_A);
    assert_eq!(
        run(
            &mut file,
            &mut mock,
            ioctl::UVM_REGISTER_GPU_VASPACE,
            &mut vas
        ),
        0
    );
    let vma = Vma {
        start: 0x5000_0000,
        end: 0x5004_0000,
        offset: 0x5000_0000,
        shared_rw: true,
        same_mm: true,
    };
    assert_eq!(file.mmap(&ENV, &mut mock, &vma).unwrap(), 0);
    let _ = mock.taken();

    // 1. rangeGroupId == 0 (UVM_RANGE_GROUP_ID_NONE) @ +0x00, requestedBase @ +0x08, length @ +0x10.
    let mut set_none = vec![0u8; 0x20];
    put64(&mut set_none, 0, 0);
    put64(&mut set_none, 8, 0x5000_0000);
    put64(&mut set_none, 16, 0x4_0000);
    assert_eq!(
        run(
            &mut file,
            &mut mock,
            ioctl::UVM_SET_RANGE_GROUP,
            &mut set_none
        ),
        0
    );
}
