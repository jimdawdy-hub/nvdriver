//! GSP / LIBOS CrashCat Firmware Crash Report Decoder (`NV_CRASHCAT_PACKET`).
//!
//! Decodes binary GSP-RM / PMU RISC-V CrashCat report packets (`NV_CRASHCAT_CAUSE_TYPE`,
//! faulting `PC`, `partition`, `task`, and trap cause) into structured diagnostics for `dmesg`.

use super::gsp_transport::{
    GSP_CRASH_REPORT_BYTES, NV_PGSP_FALCON_MAILBOX0, NV_PGSP_FALCON_MAILBOX1,
};
use super::registers::RegisterIo;
use nv_rs_abi::NvStatus;

pub const GSP_FALCON_DEBUGINFO: u32 = 0x0011_0094;
const LIBOS3: u64 = 0x4c49_424f_5333_2e31;
const INVALID: NvStatus = NvStatus(0x25);

/// Accept the two-register CrashCat wayfinder only for the caller's existing 4 KiB DMA page.
pub fn accept_gb206_group_a(io: &mut impl RegisterIo, dma: u64) -> Result<bool, NvStatus> {
    if dma == 0 || dma & (GSP_CRASH_REPORT_BYTES - 1) != 0 {
        return Err(INVALID);
    }
    let wfl0 = io.read32(GSP_FALCON_DEBUGINFO)?;
    if wfl0 != 0x0011_dead {
        return Ok(false);
    }
    let high = io.read32(NV_PGSP_FALCON_MAILBOX1)?;
    let low = io.read32(NV_PGSP_FALCON_MAILBOX0)?;
    let wfl1 = (u64::from(high) << 32) | u64::from(low);
    // SYSGPA, four 1 KiB units or one 4 KiB unit, zero reserved bits.
    if wfl1 != (dma | 0xc8) && wfl1 != (dma | 0x10) {
        return Err(INVALID);
    }
    // The producer reuses the mailboxes as PUT and GET after observing the WFL0 acknowledgement.
    io.write32(NV_PGSP_FALCON_MAILBOX1, 0)?;
    io.write32(NV_PGSP_FALCON_MAILBOX0, 0)?;
    io.write32(GSP_FALCON_DEBUGINFO, wfl0 & !(7 << 20))?;
    Ok(true)
}

/// Return the type and byte length of one published R620 CrashCat v1 packet.
pub fn v1_packet(raw: &[u8]) -> Result<(u8, usize), NvStatus> {
    let hdr = word(raw, 0)?;
    if hdr & 0x000f_ffff != 0x0001_dead {
        return Err(INVALID);
    }
    let shift = match (hdr >> 20) & 3 {
        0 => 3,
        1 => 10,
        2 => 12,
        _ => 16,
    };
    let size = 8 + ((((hdr >> 22) & 0x3ff) as usize + 1) << shift);
    if size > raw.len() {
        return Err(INVALID);
    }
    Ok(((hdr >> 32) as u8, size))
}

fn word(raw: &[u8], offset: usize) -> Result<u64, NvStatus> {
    super::ga10x_gsp::rd64(raw, offset).map_err(|_| INVALID)
}

/// Signature of the older compact report representation.
pub const CRASHCAT_MAGIC: u32 = 0x5441_4343;

/// `NV_CRASHCAT_CAUSE_TYPE` classifications.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CrashCatCause {
    Exception = 1,
    Timeout = 2,
    Watchdog = 3,
    Panic = 4,
    Unknown = 0xff,
}

impl CrashCatCause {
    pub const fn from_raw(raw: u8) -> Self {
        match raw {
            1 => Self::Exception,
            2 => Self::Timeout,
            3 => Self::Watchdog,
            4 => Self::Panic,
            _ => Self::Unknown,
        }
    }
}

/// Decoded CrashCat firmware crash summary (`NVRM: %s watchdog timeout @ pc:0x%llx, partition:%u#%u, task:%u`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CrashCatReport {
    pub version: u8,
    pub cause: CrashCatCause,
    pub partition_id: u8,
    pub task_id: u8,
    pub faulting_pc: u64,
    pub trap_cause: u64,
    pub trap_val: u64,
}

/// Decode an R620 LibOS 3 report or the older compact representation.
pub fn decode_crashcat_packet(raw: &[u8]) -> Result<CrashCatReport, NvStatus> {
    if raw.starts_with(&0xdeadu16.to_le_bytes()) {
        if v1_packet(raw)? != (0, 64) || word(raw, 8)? != LIBOS3 {
            return Err(INVALID);
        }
        let source = word(raw, 32)?;
        let reason = word(raw, 40)?;
        let data = word(raw, 56)?;
        let cause = match reason & 15 {
            0 => CrashCatCause::Exception,
            1 => CrashCatCause::Timeout,
            2 => CrashCatCause::Panic,
            3 => CrashCatCause::Watchdog,
            _ => CrashCatCause::Unknown,
        };
        return Ok(CrashCatReport {
            version: 1,
            cause,
            partition_id: source as u8,
            task_id: (source >> 24) as u8,
            faulting_pc: word(raw, 48)?,
            trap_cause: if cause == CrashCatCause::Exception {
                data
            } else {
                (reason >> 32) & 255
            },
            trap_val: if cause == CrashCatCause::Panic {
                data
            } else {
                0
            },
        });
    }
    if raw.len() < 32 {
        return Err(NvStatus(0x25)); // NV_ERR_INVALID_DATA
    }
    let magic = u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);
    if magic != CRASHCAT_MAGIC {
        return Err(NvStatus(0x25));
    }
    let version = raw[4];
    let cause = CrashCatCause::from_raw(raw[5]);
    let partition_id = raw[6];
    let task_id = raw[7];
    let faulting_pc = u64::from_le_bytes([
        raw[8], raw[9], raw[10], raw[11], raw[12], raw[13], raw[14], raw[15],
    ]);
    let trap_cause = u64::from_le_bytes([
        raw[16], raw[17], raw[18], raw[19], raw[20], raw[21], raw[22], raw[23],
    ]);
    let trap_val = u64::from_le_bytes([
        raw[24], raw[25], raw[26], raw[27], raw[28], raw[29], raw[30], raw[31],
    ]);
    Ok(CrashCatReport {
        version,
        cause,
        partition_id,
        task_id,
        faulting_pc,
        trap_cause,
        trap_val,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_gsp_libos_crashcat_watchdog_packet() {
        let mut pkt = [0u8; 32];
        pkt[0..4].copy_from_slice(&CRASHCAT_MAGIC.to_le_bytes());
        pkt[4] = 1; // v1
        pkt[5] = CrashCatCause::Watchdog as u8;
        pkt[6] = 2; // partition 2
        pkt[7] = 5; // task 5
        pkt[8..16].copy_from_slice(&0x0000_0000_0040_1234u64.to_le_bytes());
        pkt[16..24].copy_from_slice(&0x8000_0000_0000_0007u64.to_le_bytes());
        pkt[24..32].copy_from_slice(&0xdead_beefu64.to_le_bytes());

        let rep = decode_crashcat_packet(&pkt).unwrap();
        assert_eq!(rep.cause, CrashCatCause::Watchdog);
        assert_eq!(rep.partition_id, 2);
        assert_eq!(rep.task_id, 5);
        assert_eq!(rep.faulting_pc, 0x40_1234);
        assert_eq!(decode_crashcat_packet(&[0u8; 32]), Err(NvStatus(0x25)));
    }
}
