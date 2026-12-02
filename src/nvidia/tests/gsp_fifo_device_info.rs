use nv_rs_core::gpu::ga10x_gsp::{FifoDeviceTable, FifoEngineInfo};
use nv_rs_core::gpu::gsp_rpc::GspAbiVersion;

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
        bytes[8] = 1;
        assert!(table.parse(&bytes, |_| {}).is_err());
    }
}
