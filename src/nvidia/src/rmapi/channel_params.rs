//! NV_CHANNEL_ALLOC_PARAMS on the userspace and physical RM interfaces.
use crate::gpu::{chip_arch::is_gpfifo_class, ga10x_gsp as fw, gsp_rpc::GspAbiVersion};
use crate::{resources, rmapi::client::copy_driver_version};
use nv_rs_abi::NvStatus;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChannelLayout {
    R580,
    /// R615 and R620 add hHandleVASpace before the USERD handles and align the offsets to 8.
    R615,
}

impl ChannelLayout {
    pub const fn for_firmware(abi: GspAbiVersion) -> Self {
        match abi {
            GspAbiVersion::R580 => Self::R580,
            GspAbiVersion::R620 => Self::R615,
        }
    }

    pub const fn from_size(bytes: usize) -> Option<Self> {
        match bytes {
            0x170 => Some(Self::R580),
            0x178 => Some(Self::R615),
            _ => None,
        }
    }

    pub const fn userd_handles(self) -> usize {
        match self {
            Self::R580 => 0x20,
            Self::R615 => 0x24,
        }
    }

    /// Starting at userdOffset, fields move together by eight bytes.
    pub const fn tail(self, r580_offset: usize) -> usize {
        match self {
            Self::R580 => r580_offset,
            Self::R615 => r580_offset + 8,
        }
    }

    pub const fn bytes(self) -> usize {
        self.tail(0x170)
    }

    /// _kchannelSendChannelAllocRpc starts with zeroes, then copies these public fields.
    /// hObjectBuffer, hHandleVASpace, cid and the caller's private fields do not enter the RPC.
    pub fn copy_public(self, dst: &mut [u8], user: Self, src: &[u8]) -> fw::Result<()> {
        if dst.len() != self.bytes() || src.len() != user.bytes() {
            return Err(fw::Error::BadLayout);
        }
        fw::zero(dst);
        fw::copy(&mut dst[..4], &src[..4]);
        fw::copy(&mut dst[8..0x20], &src[8..0x20]);
        let d = self.userd_handles();
        let s = user.userd_handles();
        fw::copy(&mut dst[d..d + 32], &src[s..s + 32]);
        // Eight u64 offsets, followed by engineType. Skip cid, then copy subDeviceId and hObjectEccError.
        fw::copy(
            &mut dst[self.tail(0x40)..self.tail(0x84)],
            &src[user.tail(0x40)..user.tail(0x84)],
        );
        fw::copy(
            &mut dst[self.tail(0x88)..self.tail(0x90)],
            &src[user.tail(0x88)..user.tail(0x90)],
        );
        Ok(())
    }

    pub fn put_backing(self, p: &mut [u8], b: &ChannelBacking) -> fw::Result<()> {
        if p.len() != self.bytes() {
            return Err(fw::Error::BadLayout);
        }
        let mut memdesc = |off, base, size, aperture, cache| {
            let off = self.tail(off);
            fw::wr64(p, off, base)?;
            fw::wr64(p, off + 8, size)?;
            fw::wr32(p, off + 16, aperture)?;
            fw::wr32(p, off + 20, cache)
        };
        memdesc(0x90, b.instance, 0x1000, 2, 1)?;
        memdesc(0xa8, b.userd, 0x200, 2, 1)?;
        memdesc(0xc0, b.instance, 0x200, 2, 1)?;
        memdesc(0xd8, b.method, b.method_size, 1, 0)?;
        if b.error != 0 {
            memdesc(0xf8, b.error, 0x1000, 1, 0)?;
        }
        fw::wr32(p, self.tail(0xf0), b.group)?;
        fw::wr32(p, self.tail(0xf4), b.internal_flags)?;
        fw::wr32(p, self.tail(0x128), b.pid)
    }
}

/// Kernel-owned fields supplied after the caller's handles and per-subdevice offsets.
pub struct ChannelBacking {
    pub instance: u64,
    pub userd: u64,
    pub method: u64,
    pub method_size: u64,
    pub error: u64,
    pub group: u32,
    pub internal_flags: u32,
    pub pid: u32,
}

/// RM_ALLOC can omit the parameter size. Copy according to the installed userspace ABI.
pub fn allocation_parameter_size(class: u32, pointer_nonnull: bool) -> Result<u32, NvStatus> {
    let size = resources::parameter_size(class, pointer_nonnull)?;
    if size == ChannelLayout::R580.bytes() as u32 && u16::try_from(class).is_ok_and(is_gpfifo_class)
    {
        let mut version = [0; 64];
        let len = copy_driver_version(&mut version);
        if matches!(&version[..len], b"615.71.09" | b"620.73.04") {
            return Ok(ChannelLayout::R615.bytes() as u32);
        }
    }
    Ok(size)
}
