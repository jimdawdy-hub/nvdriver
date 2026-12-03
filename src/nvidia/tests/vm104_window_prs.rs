// Source expressions up to the first PCI operation, from the revisions named below.
use nv_rs_core::gpu::ga10x_gsp::bar1_layout;

const EINVAL: i32 = -22;
const ENOSPC: i32 = -28;
const MIB: u64 = 1 << 20;
const GIB: u64 = 1 << 30;
const FRAMEBUFFER: u64 = 17_103_323_136;

struct Info { fb_length: u64, heap_base: u64 }
struct Device { info: Info, bar1_size: u64, client_last: u64 }
mod fw {
pub const fn align_up(v: u64, a: u64) -> u64 {
    (v + a - 1) & !(a - 1)
}
pub const BAR1_PD0_SPAN: u64 = 512 << 20;
pub const fn bar1_identity_extent(bar1_size: u64, fb_length: u64) -> Option<(u64, usize)> {
    let fb = align_up(fb_length, BAR1_PD0_SPAN);
    let len = if bar1_size < fb { bar1_size } else { fb };
    if len == 0 || len > (512 << 30) {
        return None;
    }
    Some((len, len.div_ceil(BAR1_PD0_SPAN) as usize))
}
}
impl Device {
    // Parent of PR #204 merge af6738be.
    fn before_204(&self) -> Result<(u64, usize), i32> {
        let len = self
            .bar1_size
            .min(fw::align_up(self.info.fb_length, 512 << 20));
        let n_pd0 = (len >> 29) as usize; // one PD0 (256 x 2 MiB) per 512 MiB
        if n_pd0 == 0 || len > (512 << 30) {
            return Err(EINVAL);
        }
        Ok((len, n_pd0))
    }
    fn before_352(&self) -> Result<u64, i32> {
        let va = self.info.heap_base + 0x1000;
        Ok(va)
    }
    fn after_352(&self, mapped_len: u64) -> Result<u64, i32> {
        let va = self.info.heap_base.checked_add(0x1000).ok_or(EINVAL)?;
        if va.checked_add(0x1000).is_none_or(|end| end > mapped_len) {
            return Err(EINVAL);
        }
        Ok(va)
    }
    fn build8_check(&self, mapped_bytes: u64) -> Result<u64, i32> {
        let va = self.info.heap_base.checked_add(0xfff).ok_or(EINVAL)? & !0xfff;
        let end = va.checked_add(0x1000).ok_or(EINVAL)?;
        if end > mapped_bytes || end - 1 > self.client_last {
            return Err(ENOSPC);
        }
        Ok(va)
    }
}

#[test]
fn measured_framebuffer_and_two_apertures() {
    for (size, old_dirs, new_dirs) in [(256*MIB, None, 1), (16*GIB, Some(32), 32)] {
        let dev = Device { info: Info { fb_length: FRAMEBUFFER, heap_base: 0 }, bar1_size: size, client_last: 0x3ca3fffff };
        assert_eq!(dev.before_204().ok().map(|(_,d)| d), old_dirs);
        let upstream = fw::bar1_identity_extent(size, FRAMEBUFFER).unwrap();
        let local = bar1_layout(size, FRAMEBUFFER).unwrap();
        assert_eq!(upstream, (size, new_dirs));
        assert_eq!(local.1, new_dirs as u64);
        assert_eq!(local.0, size.min(FRAMEBUFFER)/(2*MIB)*(2*MIB));
        println!("window={} framebuffer={} pre204_dirs={:?} post204_len={} post204_dirs={} build8_len={} build8_dirs={}",size,FRAMEBUFFER,old_dirs,upstream.0,upstream.1,local.0,local.1);
        // The #352 and build 8 checks use different in-range words on these cards.
        assert_eq!(dev.before_352(), Ok(4096));
        assert_eq!(dev.after_352(upstream.0), Ok(4096));
        assert_eq!(dev.build8_check(local.0-65536), Ok(0));
    }
}

#[test]
fn heap_probe_stays_in_a_partial_window() {
    let mapped = 256*MIB;
    let mut dev = Device { info: Info { fb_length: FRAMEBUFFER, heap_base: mapped-4096 }, bar1_size: mapped, client_last: mapped-1 };
    assert_eq!(dev.before_352(), Ok(mapped));
    assert_eq!(dev.after_352(mapped), Err(EINVAL));
    assert_eq!(dev.build8_check(mapped), Ok(mapped-4096));
    dev.info.heap_base = mapped;
    assert_eq!(dev.after_352(mapped), Err(EINVAL));
    assert_eq!(dev.build8_check(mapped), Err(ENOSPC));
}
