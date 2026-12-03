use nv_rs_core::gpu::gmcapi::{Nvkv, si_key};

#[test]
fn normal_kernel_name_with_or_without_its_c_terminator_encodes_identically() {
    fn encode(name: &[u8]) -> [u64; 4] {
        let mut words = [0; 4];
        Nvkv::new(&mut words).string8(si_key::KERNEL_DRIVER_NAME, name);
        words
    }
    assert_eq!(encode(b"nvidia"), encode(b"nvidia\0"));
}
