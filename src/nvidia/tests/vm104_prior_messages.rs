use nv_rs_core::gpu::gmcapi::{self, Nvkv, NvkvValue, sc_key};
use nv_rs_core::gpu::gsp_rpc::{self, NVDM_TYPE_RM_RPC, RPC_HEADER_BYTES, RpcHeader};

#[test]
fn r620_plaintext_element_round_trip_at_the_documented_size() {
    let mut frame = vec![0; 65_536];
    let payload_len = frame.len() - 24 - RPC_HEADER_BYTES;
    let body = vec![0x3c; payload_len];
    let header = RpcHeader::request(gsp_rpc::func::GSP_RM_CONTROL, payload_len as u32, 1, 0);
    let result = gsp_rpc::pack_message_620(&mut frame, NVDM_TYPE_RM_RPC, &header, &body, false, None);
    assert_eq!(result, Ok((65_536, 16)));
    assert!(gsp_rpc::unpack_message_620(&frame, false).is_ok());
}

#[test]
fn r620_configuration_preserves_two_present_empty_entries() {
    let mut words = [0; 2];
    Nvkv::new(&mut words).seq32(sc_key::INTERNAL_CLIENT_HANDLE, &[]);
    words[1] = (gmcapi::NVKV_OPCODE_ARRAY8 << 28) | u64::from(sc_key::GPU_NAME_STRING);
    let mut seen = Vec::new();
    let used = gmcapi::decode(&words, |key, _, value| {
        match value {
            NvkvValue::Seq32 { count, .. } | NvkvValue::Array8 { count, .. } => seen.push((key, count)),
            _ => panic!("unexpected configuration type"),
        }
    });
    assert_eq!(used, Ok(2));
    assert_eq!(seen, [(sc_key::INTERNAL_CLIENT_HANDLE, 0), (sc_key::GPU_NAME_STRING, 0)]);
}
