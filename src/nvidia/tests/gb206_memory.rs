use nv_rs_core::gpu::ga10x_gsp::bar1_layout;

#[test]
fn partial_bar1_directory_covers_only_installed_memory() {
    assert_eq!(bar1_layout(256 << 20, 16 << 30), Some((256 << 20, 1)));
    assert_eq!(bar1_layout(2 << 30, (513 << 20) + 4096), Some((512 << 20, 1)));
    assert_eq!(bar1_layout(1 << 30, 1 << 30), Some((1 << 30, 2)));
    assert_eq!(bar1_layout(512 << 30, 512 << 30), None);
    assert_eq!(bar1_layout(1 << 20, 16 << 30), None);
}
