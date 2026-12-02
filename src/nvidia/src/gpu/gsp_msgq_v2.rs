//! R620 non-confidential GSP queues: gsp_init_args.h, msgq_priv.h and message_queue_cpu.c.
use super::ga10x_gsp::{rd16, rd32, rd64, wr16, wr32, wr64, zero, Error, Result};
use super::gsp_rpc::{
    mctp_create_nvdm_header, mctp_create_transport_header, GmcApiHeader, GMCAPI_HEADER_BYTES,
    MCTP_MAGIC, MSG_ELEM_HDR_620_NO_ENC, NVDM_TYPE_GMCAPI, NVDM_TYPE_RM_RPC,
};

pub const PAGE: usize = 4096;
pub const CMD_BYTES: usize = 256 * 1024;
pub const STATUS_BYTES: usize = 512 * 1024;
pub const CMD_OFFSET: usize = PAGE;
pub const STATUS_OFFSET: usize = CMD_OFFSET + CMD_BYTES;
pub const TOTAL_BYTES: usize = STATUS_OFFSET + STATUS_BYTES;
pub const CMD_COUNT: u32 = (CMD_BYTES / PAGE - 1) as u32;
pub const MAX_MESSAGE: usize = PAGE * 16;
const PTE_COUNT: usize = TOTAL_BYTES / PAGE;
const PREFIX: usize = MSG_ELEM_HDR_620_NO_ENC;

pub fn write_headers(buf: &mut [u8], dma: u64) -> Result<()> {
    let head = buf.get_mut(..CMD_OFFSET + 32).ok_or(Error::Truncated)?;
    if dma & (PAGE as u64 - 1) != 0 || dma.checked_add(TOTAL_BYTES as u64 - 1).is_none() {
        return Err(Error::BadLayout);
    }
    zero(head);
    for i in 0..PTE_COUNT {
        wr64(head, i * 8, dma + (i * PAGE) as u64)?;
    }
    let hdr = &mut head[CMD_OFFSET..];
    wr16(hdr, 0, 2)?;
    wr32(hdr, 4, CMD_BYTES as u32)?;
    wr32(hdr, 8, PAGE as u32)?;
    wr32(hdr, 12, CMD_COUNT)?;
    wr32(hdr, 16, PAGE as u32)
}

/// Resolve queue headers using the offsets and page addresses actually visible to firmware.
pub fn queue_header_addresses(args: &[u8], ptes: &[u8]) -> Result<(u64, u64)> {
    if rd32(args, 0)? != u32::from_le_bytes(*b"GSP ")
        || rd16(args, 4)? != 200
        || rd64(args, 24)? != rd64(ptes, 0)?
    {
        return Err(Error::BadLayout);
    }
    let entries = u64::from(rd32(args, 68)?);
    if entries != PTE_COUNT as u64 {
        return Err(Error::BadLayout);
    }
    let resolve = |field| {
        let off = rd64(args, field)?;
        if off % PAGE as u64 != 0 || off / PAGE as u64 >= entries {
            return Err(Error::BadLayout);
        }
        let address = rd64(ptes, (off / PAGE as u64 * 8) as usize)?;
        if address == 0 || address % PAGE as u64 != 0 {
            return Err(Error::BadLayout);
        }
        Ok(address)
    };
    Ok((resolve(32)?, resolve(40)?))
}

/// All unused R620 GSP_ARGUMENTS_CACHED fields must be zero, including resume state.
pub fn write_rm_args(
    buf: &mut [u8],
    dma: u64,
    gpu_instance: u32,
    dmem_stack: bool,
    ucodes_radix3: u64,
    ucodes_size: u64,
) -> Result<()> {
    if ucodes_radix3 == 0 || ucodes_radix3 & (PAGE as u64 - 1) != 0 || ucodes_size == 0 {
        return Err(Error::BadLayout);
    }
    const SIZE: u16 = 200;
    let args = buf.get_mut(..usize::from(SIZE)).ok_or(Error::Truncated)?;
    zero(args);
    wr32(args, 0, u32::from_le_bytes(*b"GSP "))?;
    wr16(args, 4, SIZE)?;
    wr64(args, 8, if dmem_stack { 2 } else { 0 })?;
    wr64(args, 24, dma)?;
    wr64(args, 32, CMD_OFFSET as u64)?;
    wr64(args, 40, STATUS_OFFSET as u64)?;
    wr32(args, 48, PREFIX as u32)?;
    wr32(args, 52, PAGE as u32)?;
    wr32(args, 56, MAX_MESSAGE as u32)?;
    wr32(args, 60, 4)?;
    wr32(args, 64, 12)?;
    wr32(args, 68, PTE_COUNT as u32)?;
    wr32(args, 100, gpu_instance)?;
    wr64(args, 152, ucodes_radix3)?;
    wr64(args, 160, ucodes_size)
}

/// GSP_ARGUMENTS_CACHED.rmStateMonitorBufferArgs is an optional contiguous 4 KiB page.
pub fn write_rm_state_monitor(args: &mut [u8], dma: Option<u64>) -> Result<()> {
    let region = args.get_mut(136..152).ok_or(Error::Truncated)?;
    let (address, size) = match dma {
        Some(address) if address & (PAGE as u64 - 1) != 0 => return Err(Error::BadLayout),
        Some(address) => (address, PAGE as u64),
        None => (0, 0),
    };
    wr64(region, 0, address)?;
    wr64(region, 8, size)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatusQueue {
    pub first: u32,
    pub count: u32,
}

impl StatusQueue {
    /// The GSP publishes this header. Read the geometry before accepting a DMA index.
    pub fn link(hdr: &[u8]) -> Result<Self> {
        let first = rd32(hdr, 16)?;
        let count = rd32(hdr, 12)?;
        if rd16(hdr, 0)? != 2
            || rd32(hdr, 4)? != STATUS_BYTES as u32
            || rd32(hdr, 8)? != PAGE as u32
            || !(32..=(STATUS_BYTES - PAGE) as u32).contains(&first)
            || count != (STATUS_BYTES as u32 - first) / PAGE as u32
        {
            return Err(Error::BadLayout);
        }
        Ok(Self { first, count })
    }
}

pub fn queued(head: u32, tail: u32, count: u32) -> Result<u32> {
    let used = head.wrapping_sub(tail);
    if count == 0 || used > count {
        return Err(Error::BadLayout);
    }
    Ok(used)
}

/// Type and size of an unencrypted message, from its first 24 bytes.
pub fn prefix(buf: &[u8]) -> Result<(u8, usize)> {
    if !matches!(rd32(buf, 0)?, MCTP_MAGIC | super::gsp_rpc::MCTP_MAGIC_SEEN) {
        return Err(Error::BadMagic);
    }
    let size = rd32(buf, 4)? as usize;
    let mctp = rd32(buf, 8)?;
    let nvdm = rd32(buf, 12)?;
    let ty = super::gsp_rpc::nvdm_header_type(nvdm);
    if super::gsp_rpc::mctp_header_version(mctp) != 1 || nvdm != mctp_create_nvdm_header(ty) {
        return Err(Error::Unsupported);
    }
    if !(PREFIX..=MAX_MESSAGE).contains(&size) || rd32(buf, 16)? as usize != size - PREFIX {
        return Err(Error::BadLayout);
    }
    if ty != NVDM_TYPE_RM_RPC && ty != NVDM_TYPE_GMCAPI {
        return Err(Error::Unsupported);
    }
    Ok((ty, size))
}

pub fn frame_gmc(
    out: &mut [u8],
    command: u32,
    sequence: u64,
    max_reply: u32,
    body: &[u8],
) -> Result<usize> {
    let payload = GMCAPI_HEADER_BYTES
        .checked_add(body.len())
        .ok_or(Error::BadLayout)?;
    let size = PREFIX.checked_add(payload).ok_or(Error::BadLayout)?;
    if size > MAX_MESSAGE || max_reply as usize > MAX_MESSAGE - PREFIX - GMCAPI_HEADER_BYTES {
        return Err(Error::BadLayout);
    }
    let buf = out.get_mut(..size).ok_or(Error::Truncated)?;
    wr32(buf, 0, MCTP_MAGIC)?;
    wr32(buf, 4, size as u32)?;
    wr32(buf, 8, mctp_create_transport_header(1, 1, 0, 0, 0))?;
    wr32(buf, 12, mctp_create_nvdm_header(NVDM_TYPE_GMCAPI))?;
    wr32(buf, 16, payload as u32)?;
    wr32(buf, 20, 0)?;
    GmcApiHeader::request(command, body.len() as u32, sequence, max_reply)
        .encode(&mut buf[PREFIX..])
        .map_err(|_| Error::Truncated)?;
    super::ga10x_gsp::copy(&mut buf[PREFIX + GMCAPI_HEADER_BYTES..], body);
    Ok(size)
}

#[cfg(test)]
mod tests {

    #[test]
    fn gb206_init_args_advertise_required_external_microcode() {
        let mut args = [0; 200];
        write_rm_args(&mut args, 0x31200000, 0, true, 0x33000000, 56_128_512).unwrap();
        // offsetof(GSP_ARGUMENTS_CACHED, bindataArgs) in NVIDIA's R620 ABI.
        // A release-matched ucodes_ga10x.bin is 56,128,512 bytes for 620.73.04.
        assert_eq!(rd64(&args, 152).unwrap(), 0x33000000);
        assert_eq!(rd64(&args, 160).unwrap(), 56_128_512);
    }

    #[test]
    fn consumed_magic_keeps_its_slot_count_for_acknowledgement() {
        let mut buf = [0; 70];
        let n = frame_gmc(&mut buf, 0x10001, 1, 0, &[]).unwrap();
        buf[..4].copy_from_slice(&super::super::gsp_rpc::MCTP_MAGIC_SEEN.to_le_bytes());
        assert_eq!(prefix(&buf), Ok((NVDM_TYPE_GMCAPI, n)));
    }

    use super::*;

    #[test]
    fn r620_queue_boot_image() {
        let mut hdr = [0xa5; CMD_OFFSET + 32];
        let mut args = [0xa5; 200];
        write_headers(&mut hdr, 0x100000).unwrap();
        write_rm_args(&mut args, 0x100000, 3, true, 0x200000, 0x4000).unwrap();
        assert_eq!(rd64(&hdr, 192 * 8), Ok(0x1c0000));
        assert_eq!(&hdr[CMD_OFFSET..CMD_OFFSET + 4], &[2, 0, 0, 0]);
        assert_eq!(rd32(&hdr, CMD_OFFSET + 12), Ok(63));
        assert_eq!(rd32(&hdr, CMD_OFFSET + 16), Ok(4096));
        assert_eq!(&args[..6], b"GSP \xc8\x00");
        assert_eq!(rd64(&args, 8), Ok(2));
        assert_eq!(rd64(&args, 24), Ok(0x100000));
        assert_eq!(rd64(&args, 40), Ok(0x41000));
        assert_eq!(rd32(&args, 48), Ok(24));
        assert_eq!(rd32(&args, 68), Ok(193));
        assert_eq!(rd32(&args, 100), Ok(3));
        assert_eq!(
            queue_header_addresses(&args, &hdr),
            Ok((0x101000, 0x141000))
        );
        // The firmware follows the PTE, even if this status page is elsewhere in DMA space.
        wr64(&mut hdr, STATUS_OFFSET / PAGE * 8, 0x9b00000).unwrap();
        assert_eq!(
            queue_header_addresses(&args, &hdr),
            Ok((0x101000, 0x9b00000))
        );
        wr64(&mut args, 40, TOTAL_BYTES as u64).unwrap();
        assert!(queue_header_addresses(&args, &hdr).is_err());
        assert!(args[104..152].iter().chain(&args[168..]).all(|&b| b == 0));
        assert!(write_rm_args(&mut args, 0x100000, 3, true, 0x200001, 0x4000).is_err());
        assert!(write_rm_args(&mut args, 0x100000, 3, true, 0x200000, 0).is_err());
        assert!(write_headers(&mut hdr, u64::MAX).is_err());
    }

    #[test]
    fn cursor_wrap_and_firmware_header_validation() {
        assert_eq!(queued(2, u32::MAX, 127), Ok(3));
        assert_eq!(queued(127, 0, 127), Ok(127));
        assert!(queued(0, 1, 127).is_err());
        let mut hdr = [0; 32];
        assert!(StatusQueue::link(&hdr).is_err());
        for (off, val) in [(0, 2), (4, 0x80000), (8, 4096), (12, 127), (16, 4096)] {
            wr32(&mut hdr, off, val).unwrap();
        }
        assert_eq!(
            StatusQueue::link(&hdr),
            Ok(StatusQueue {
                first: 4096,
                count: 127
            })
        );
        wr32(&mut hdr, 16, 31).unwrap();
        assert!(StatusQueue::link(&hdr).is_err());
    }

    #[test]
    fn gmc_frame_has_no_rpc_header() {
        let mut buf = [0xcc; 72];
        let size = frame_gmc(&mut buf, 0x10001, 7, 48 * 1024, &[0x55; 8]).unwrap();
        assert_eq!(prefix(&buf), Ok((0x26, 72)));
        assert_eq!(rd32(&buf, 24), Ok(0x10001));
        assert_eq!(rd32(&buf, 28), Ok(8));
        assert_eq!(rd64(&buf, 32), Ok(7));
        assert_eq!(rd32(&buf, 40), Ok(48 * 1024));
        assert_eq!(&buf[64..size], &[0x55; 8]);
        buf[16] = 0;
        assert!(prefix(&buf).is_err());
    }
}
