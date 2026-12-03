use nv_rs_abi::{CardInfo, Wire};
use nv_rs_core::rmapi::{
    client, status,
    system::{Gpu, GpuTable},
};

fn put(packet: &mut [u8], offset: usize, value: u32) {
    packet[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn get(packet: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(packet[offset..offset + 4].try_into().unwrap())
}

fn main() {
    let mut system = GpuTable::new();
    let ids = [0x0200, 0x0300];
    for (minor, id) in ids.into_iter().enumerate() {
        let mut card = CardInfo::decode(&[0; CardInfo::SIZE]).unwrap();
        card.gpu_id = id;
        card.minor_number = minor as u32;
        system
            .add(Gpu {
                card,
                extra: 0,
                excluded: false,
                attached: None,
                facts: None,
                opens: 0,
            })
            .unwrap();
        system.open(minor as u32).unwrap();
    }
    println!("Offline host control replies for two PCIe-only GPU entries");
    for setting in [0, 0x11] {
        system.force_p2p = setting;
        let mut pair = [0; 176];
        put(&mut pair, 0, ids[0]);
        put(&mut pair, 4, ids[1]);
        put(&mut pair, 128, 2);
        assert_eq!(client::p2p_get_caps_v2(&system, &mut pair), status::OK);
        let mut matrix = [0; 1352];
        put(&mut matrix, 0, 2);
        put(&mut matrix, 8, ids[0]);
        put(&mut matrix, 12, ids[1]);
        assert_eq!(client::p2p_caps_matrix(&system, &mut matrix), status::OK);
        let result = [get(&pair, 132), get(&matrix, 76), get(&matrix, 104)];
        println!(
            "force_p2p={setting:#x} pair={:#x} matrix[0,1]={:#x} matrix[1,0]={:#x}",
            result[0], result[1], result[2]
        );
        assert_eq!(result, [0x47; 3]);
    }
}
