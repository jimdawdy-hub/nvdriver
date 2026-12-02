use nv_rs_core::gpu::ga10x_gsp::{FifoDeviceTable, FifoEngineInfo};
use nv_rs_core::gpu::gsp_rpc::GspAbiVersion;

#[test]
fn gb206_lists_its_firmware_reported_copy_engines() {
    use nv_rs_core::gpu::ga10x_gsp::StaticInfo;

    let mut info = StaticInfo::default();
    // Both stock cards report COPY0, COPY4, COPY7 and allocate channel groups for COPY4 and COPY7.
    info.engine_caps[0] = (1 << 9) | (1 << 13) | (1 << 16);
    let ce_mask = |info: &StaticInfo, chip, copy4_runlist| {
        (0..10).fold(0, |mask, i| {
            mask | (u32::from(info.user_engine_exposed(chip, 9 + i, copy4_runlist)) << i)
        })
    };
    assert_eq!(ce_mask(&info, 0x1b6, true), 0x91);
    assert_eq!(ce_mask(&info, 0x1b6, false), 0x81);
    assert_eq!(ce_mask(&info, 0x172, true), 0x81);
    info.engine_caps[0] &= !(1 << 13);
    assert_eq!(ce_mask(&info, 0x1b6, true), 0x81);
    info.engine_caps[1] |= 1 << (0x26 - 32);
    assert!(!info.user_engine_exposed(0x1b6, 0x26, true));
    assert!(!info.user_engine_exposed(0x1b6, 96, true));
}

#[test]
fn fifo_device_table_reads_second_engine_using_firmware_record_size() {
    for (abi, stride) in [(GspAbiVersion::R580, 100), (GspAbiVersion::R620, 108)] {
        let table = FifoDeviceTable::for_abi(abi);
        assert_eq!(table.bytes(), 12 + 32 * stride);
        let mut bytes = vec![0; table.bytes()];
        bytes[4] = 2;
        let second = 12 + stride;
        for (dword, value) in [(2, 9u32), (3, 73), (11, 0x428000), (14, 0x409000)] {
            bytes[second + 4 * dword..second + 4 * dword + 4].copy_from_slice(&value.to_le_bytes());
        }
        let mut engines = vec![];
        assert_eq!(table.parse(&bytes, |e| engines.push(e)), Ok((2, false)));
        assert_eq!(
            engines[1],
            FifoEngineInfo {
                engine: 9,
                runlist: 73,
                runlist_pri: 0x428000,
                chram_pri: 0x409000
            }
        );
        bytes[4] = 33;
        assert!(table.parse(&bytes, |_| {}).is_err());
        bytes[4] = 0;
        bytes[8] = 2;
        assert!(table.parse(&bytes, |_| {}).is_err());
    }
}

#[test]
fn fifo_can_advance_over_an_empty_device_window() {
    for abi in [GspAbiVersion::R580, GspAbiVersion::R620] {
        let table = FifoDeviceTable::for_abi(abi);
        let mut window = vec![0; table.bytes()];
        window[8] = 1;
        assert_eq!(
            table.parse(&window, |_| panic!("empty window")),
            Ok((0, true))
        );
    }
}

#[test]
fn nonstall_interrupt_control_uses_firmware_parameter_size() {
    use nv_rs_core::gpu::ga10x_gsp::interrupt_table_bytes;

    assert_eq!(interrupt_table_bytes(GspAbiVersion::R580), 0x840);
    assert_eq!(interrupt_table_bytes(GspAbiVersion::R620), 0x850);
}

#[test]
fn retained_channel_uses_its_own_registers_and_gpu_doorbell_layout() {
    use nv_rs_core::gpu::chip_arch::ArchFamily;
    let engine = FifoEngineInfo {
        engine: 9,
        runlist: 73,
        runlist_pri: 0x428000,
        chram_pri: 0x409000,
    };
    let bar0_size = 16u64 << 20;
    let gb = engine
        .submission(ArchFamily::Blackwell2, 0x2ab, bar0_size)
        .unwrap();
    assert_eq!(
        (gb.chram, gb.doorbell, gb.token, gb.clear_token),
        (0x409aac, 0xbb0090, 0x404902ab, 0x404902ab)
    );
    for family in [ArchFamily::Hopper, ArchFamily::Blackwell1] {
        let old = engine.submission(family, 0x2ab, bar0_size).unwrap();
        assert_eq!((old.token, old.clear_token), (0x4902ab, 0x4902ab));
    }
    let ga = engine
        .submission(ArchFamily::Ampere, 0x2ab, bar0_size)
        .unwrap();
    assert_eq!(
        (ga.doorbell, ga.token, ga.clear_token),
        (0x428090, 0x2ab, 0x4902ab)
    );
    assert!(engine
        .submission(ArchFamily::Blackwell2, 0x1000, bar0_size)
        .is_none());
    assert!(engine
        .submission(ArchFamily::Blackwell2, 0x2ab, 0xb00000)
        .is_none());
    assert!(FifoEngineInfo {
        chram_pri: u32::MAX,
        ..engine
    }
    .submission(ArchFamily::Ampere, 0, bar0_size)
    .is_none());
}

#[test]
fn usermode_work_tokens_follow_the_doorbell_on_each_chip() {
    use nv_rs_core::gpu::{chip_arch::ArchFamily, ga10x_gsp::usermode_work_submit_token};
    // Stock GB206 returns these values for owned channels on GR and both copy runlists.
    for (runlist, chid, expected) in [(0, 2, 0x40000002), (13, 6, 0x400d0006), (16, 3, 0x40100003)]
    {
        assert_eq!(
            usermode_work_submit_token(ArchFamily::Blackwell2, runlist, chid),
            Some(expected)
        );
    }
    assert_eq!(
        usermode_work_submit_token(ArchFamily::Blackwell1, 13, 6),
        Some(0xd0006)
    );
    assert_eq!(
        usermode_work_submit_token(ArchFamily::Rubin, 13, 6),
        Some(0x400d0006)
    );
    assert_eq!(
        usermode_work_submit_token(ArchFamily::Blackwell2, 128, 0),
        None
    );
    assert_eq!(
        usermode_work_submit_token(ArchFamily::Blackwell2, 0, 4096),
        None
    );
}

#[test]
fn progress_samples_only_two_polls_from_the_same_live_client() {
    use nv_rs_core::gpu::ga10x_gsp::FifoProgressPolls;

    let mut polls = FifoProgressPolls::default();
    assert_eq!(polls.sample(100, 0), None);
    assert_eq!(polls.sample(0, 42), None);
    assert_eq!(polls.sample(100, 42), Some(1));
    for expected in 2..=100 {
        assert_eq!(polls.sample(100, 7), None);
        assert_eq!(polls.sample(200, 42), None);
        assert_eq!(polls.sample(100, 42), (expected == 8).then_some(8));
    }
}

#[test]
fn fifo_progress_words_fit_the_owned_page_and_identity_aperture() {
    use nv_rs_core::gpu::ga10x_gsp::{gb206_chram_offset, FifoProgressWord::*};

    let base = 0x800000;
    let len = 0x6000;
    let aperture = 0xfff0000;
    assert_eq!(
        UserdPut.bar1_word(base, len, base + 0x2200, aperture),
        Some((base + 0x2000, 0x28c))
    );
    assert_eq!(
        SavedRamfcGet.bar1_word(base, 0x1000, base, aperture),
        Some((base, 0x98))
    );
    assert_eq!(
        SavedRamfcGet.bar1_word(aperture, 0x1000, aperture, aperture),
        None
    );
    assert_eq!(UserdPut.bar1_word(base, len, base - 0x200, aperture), None);
    assert_eq!(UserdPut.bar1_word(base, len, base + len, aperture), None);
    assert_eq!(
        UserdPut.bar1_word(base + 0x200, 0x200, base + 0x200, aperture),
        None
    );
    assert_eq!(UserdPut.bar1_word(base, len, base + 1, aperture), None);
    assert_eq!(
        UserdPut.bar1_word(u64::MAX - 0xfff, 0x1000, u64::MAX - 0xfff, u64::MAX),
        None
    );
    assert_eq!(gb206_chram_offset(0x409000, 8), Some(0x409020));
    assert_eq!(gb206_chram_offset(0x409000, 2047), Some(0x40affc));
    assert_eq!(gb206_chram_offset(0x409000, 2048), None);
    assert_eq!(gb206_chram_offset(0, 0), None);
    assert_eq!(gb206_chram_offset(1, 0), None);
    assert_eq!(gb206_chram_offset(0xffff_fffc, 1), None);
}
