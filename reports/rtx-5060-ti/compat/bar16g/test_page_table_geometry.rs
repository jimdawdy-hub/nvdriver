use nv_rs_core::gpu::ga10x_gsp::bar1_layout;
use nv_rs_core::uvm::page_table::PageTableFormat;
use std::collections::BTreeMap;

const TABLE_BASE: u64 = 0x20_0000;
const ADDRESS: u64 = 0x000f_ffff_ffff_f000;
const LARGE_PAGE: u64 = 2 << 20;

#[derive(Debug, PartialEq, Eq)]
enum Target {
    Video(u64),
    Doorbell(u64),
}

fn walk(tables: &BTreeMap<u64, u64>, va: u64) -> Option<Target> {
    let mut node = TABLE_BASE;
    for shift in [47, 38, 29] {
        let entry = *tables.get(&(node + ((va >> shift) & 511) * 8))?;
        assert_eq!(entry & 0xfff, 0xa);
        node = entry & ADDRESS;
    }
    let slot = node + ((va >> 21) & 255) * 16;
    let leaf = *tables.get(&slot)?;
    if leaf & 1 != 0 {
        assert_eq!(leaf & 0xfff, 0x81);
        return Some(Target::Video((leaf & ADDRESS) | (va & (LARGE_PAGE - 1))));
    }
    let small = *tables.get(&(slot + 8))? & ADDRESS;
    let leaf = *tables.get(&(small + ((va >> 12) & 511) * 8))?;
    let target = (leaf & ADDRESS) | (va & 4095);
    match leaf & 0xfff {
        0x81 => Some(Target::Video(target)),
        0xf8d => Some(Target::Doorbell(target)),
        _ => panic!("unexpected 4 KiB entry {leaf:#x}"),
    }
}

fn main() {
    let args: Vec<u64> = std::env::args()
        .skip(1)
        .map(|s| s.parse().unwrap())
        .collect();
    let [fb_bytes, scratch_start, scratch_bytes] = args[..] else {
        panic!("pass firmware framebuffer bytes, traced offset and traced size");
    };
    let scratch_last = scratch_start.checked_add(scratch_bytes).unwrap() - 1;
    for aperture in [256 << 20, 16 << 30] {
        let (len, dirs) = bar1_layout(aperture, fb_bytes).unwrap();
        let format = PageTableFormat::V3;
        let mut tables = BTreeMap::new();
        format.write_bar1_tables(TABLE_BASE, len, dirs, |p, e| {
            tables.insert(p, e);
        });
        let end = format
            .write_gb206_bar1_doorbell(TABLE_BASE, len, dirs, |p, e| {
                tables.insert(p, e);
            })
            .unwrap();
        assert_eq!(len, aperture.min(fb_bytes) / LARGE_PAGE * LARGE_PAGE);
        assert_eq!(end, len - 65536);
        assert!(
            tables
                .keys()
                .all(|&p| (TABLE_BASE..TABLE_BASE + (4 + dirs) * 4096).contains(&p))
        );
        for first in (0..len - LARGE_PAGE).step_by(LARGE_PAGE as usize) {
            for va in [first, first + LARGE_PAGE - 1] {
                assert_eq!(walk(&tables, va), Some(Target::Video(va)));
            }
        }
        for first in (len - LARGE_PAGE..len).step_by(4096) {
            for va in [first, first + 4095] {
                let target = if va < end {
                    Target::Video(va)
                } else {
                    Target::Doorbell(0x30000 + va - end)
                };
                assert_eq!(walk(&tables, va), Some(target));
            }
        }
        assert_eq!(walk(&tables, len), None);
        for va in [scratch_start, scratch_last] {
            let expected = (aperture == 16 << 30).then_some(Target::Video(va));
            assert_eq!(walk(&tables, va), expected);
        }
        println!("{aperture}\t{len}\t{dirs}\t{end}\t{}", scratch_last < end);
    }
}
