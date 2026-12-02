//! NVIDIA R615 user parameter blocks whose arrays grew in R620 firmware.
use crate::gpu::ga10x_gsp::{copy, zero};
use crate::rmapi::status;
use nv_rs_abi::NvStatus;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum R615Layout {
    GpuInfo,
    Ecc,
    Nvlink,
}

pub const fn firmware_layout(cmd: u32, bytes: usize) -> Option<R615Layout> {
    match (cmd, bytes) {
        (0x2080_0102, 580) => Some(R615Layout::GpuInfo),
        (0x2080_012f, 1664) => Some(R615Layout::Ecc),
        (0x2080_3002, 13864) => Some(R615Layout::Nvlink),
        _ => None,
    }
}

impl R615Layout {
    pub const fn firmware_size(self) -> usize {
        match self {
            Self::GpuInfo => 588,
            Self::Ecc => 1824,
            Self::Nvlink => 27704,
        }
    }

    fn user_size(self) -> usize {
        match self {
            Self::GpuInfo => 580,
            Self::Ecc => 1664,
            Self::Nvlink => 13864,
        }
    }

    // (R615 offset, R620 offset, common bytes) from ctrl2080gpu.h and ctrl2080nvlink.h.
    fn fields(self) -> &'static [(usize, usize, usize)] {
        match self {
            Self::GpuInfo => &[(0, 0, 580)],
            Self::Ecc => &[(0, 0, 1640), (1640, 1800, 24)],
            Self::Nvlink => &[(0, 0, 24), (24, 32, 2), (32, 40, 13824), (13856, 27688, 8)],
        }
    }

    fn check(self, user: &[u8], fw: &[u8]) -> Result<(), NvStatus> {
        if user.len() != self.user_size() || fw.len() != self.firmware_size() {
            return Err(status::INVALID_ARGUMENT);
        }
        Ok(())
    }

    pub fn encode(self, user: &[u8], fw: &mut [u8]) -> Result<(), NvStatus> {
        self.check(user, fw)?;
        if self == Self::GpuInfo && u32::from_le_bytes([user[0], user[1], user[2], user[3]]) > 72 {
            return Err(status::INVALID_ARGUMENT);
        }
        zero(fw);
        for &(src, dst, len) in self.fields() {
            copy(&mut fw[dst..dst + len], &user[src..src + len]);
        }
        Ok(())
    }

    pub fn decode(self, fw: &[u8], user: &mut [u8]) -> Result<(), NvStatus> {
        self.check(user, fw)?;
        if self == Self::GpuInfo && u32::from_le_bytes([fw[0], fw[1], fw[2], fw[3]]) > 72 {
            return Err(status::INVALID_DATA);
        }
        if self == Self::Nvlink && fw[8] > 1 && fw[24..32].iter().any(|&b| b != 0) {
            return Err(status::NOT_SUPPORTED);
        }
        for &(dst, src, len) in self.fields() {
            copy(&mut user[dst..dst + len], &fw[src..src + len]);
        }
        if self == Self::Nvlink {
            user[8] = user[8].min(1);
        }
        Ok(())
    }
}
