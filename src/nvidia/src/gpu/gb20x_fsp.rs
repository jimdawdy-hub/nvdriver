//! GB20x production FMC containers and the R620 FSP chain-of-trust boot request.
//! Wire layouts: NVIDIA `gspifpub.h`, `kern_fsp_cot_payload.h`, and `kern_fsp_gh100.c`.

use super::ga10x_gsp::{copy, rd32, span, wr16, wr32, wr64, zero, Error, Result};
use super::gsp_rpc::{mctp_create_nvdm_header, mctp_create_transport_header};
use super::registers::RegisterIo;
use nv_rs_abi::NvStatus;

pub const ARG_BYTES: usize = 256;
pub const COT_PACKET_BYTES: usize = 868;
const SECTION_TABLE_END: usize = 52 + 6 * 40;
const COT: u8 = 0x14;
const RESPONSE: u8 = 0x15;

/// Borrowed sections of NVIDIA's `fmc-<release>.bin`; the FSP authenticates the image.
pub struct FmcImage<'a> {
    pub image: &'a [u8],
    hash: &'a [u8],
    key: &'a [u8],
    signature: &'a [u8],
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & 0u32.wrapping_sub(crc & 1));
        }
    }
    !crc
}

impl<'a> FmcImage<'a> {
    /// NVIDIA's Nouveau extractor emits ELF32 with a null header, a name table
    /// and four CRC-tagged binary sections. No code from the ELF executes on the CPU.
    pub fn parse(file: &'a [u8]) -> Result<Self> {
        const HEADER: [u32; 13] = [
            0x464c_457f,
            0x0001_0101,
            0,
            0,
            0,
            1,
            0,
            0,
            52,
            0,
            52,
            40 << 16,
            6 | (1 << 16),
        ];
        for (i, word) in HEADER.iter().enumerate() {
            if rd32(file, i * 4)? != *word {
                return Err(Error::BadLayout);
            }
        }
        let table = span(file, 52, 6 * 40)?;
        if table[..40].iter().any(|&b| b != 0) {
            return Err(Error::BadLayout);
        }
        let section = |hdr: &[u8]| -> Result<&'a [u8]> {
            let begin = rd32(hdr, 16)? as usize;
            if begin < SECTION_TABLE_END {
                return Err(Error::BadLayout);
            }
            let data = span(file, begin, rd32(hdr, 20)? as usize)?;
            let expected_crc = rd32(hdr, 28)?;
            if expected_crc != 0 && crc32(data) != expected_crc {
                return Err(Error::BadLayout);
            }
            Ok(data)
        };
        let strhdr = &table[40..80];
        if rd32(strhdr, 4)? != 3 || rd32(strhdr, 8)? != 0x20 {
            return Err(Error::BadLayout);
        }
        let names = section(strhdr)?;
        let (mut image, mut hash, mut key, mut sig) = (None, None, None, None);
        for hdr in table[80..].as_chunks::<40>().0 {
            if rd32(hdr, 4)? != 1 || rd32(hdr, 8)? != 0xfff0_0102 {
                return Err(Error::BadLayout);
            }
            let tail = names
                .get(rd32(hdr, 0)? as usize..)
                .ok_or(Error::BadLayout)?;
            let end = tail.iter().position(|&b| b == 0).ok_or(Error::BadLayout)?;
            let data = section(hdr)?;
            let slot = match &tail[..end] {
                b"image" if !data.is_empty() => &mut image,
                b"hash" if data.len() == 48 => &mut hash,
                b"publickey" if data.len() == 97 => &mut key,
                b"signature" if data.len() == 96 => &mut sig,
                _ => return Err(Error::BadLayout),
            };
            if slot.replace(data).is_some() {
                return Err(Error::BadLayout);
            }
        }
        Ok(Self {
            image: image.ok_or(Error::NotFound)?,
            hash: hash.ok_or(Error::NotFound)?,
            key: key.ok_or(Error::NotFound)?,
            signature: sig.ok_or(Error::NotFound)?,
        })
    }

    /// Encode one FSP EMEM packet for a normal cold boot of a GB20x physical function.
    pub fn boot_packet(
        &self,
        out: &mut [u8],
        fmc_dma: u64,
        args_dma: u64,
        pmu_bytes: u32,
    ) -> Result<()> {
        if out.len() != COT_PACKET_BYTES || !distinct_pages(fmc_dma, args_dma) {
            return Err(Error::BadLayout);
        }
        zero(out);
        wr32(out, 0, mctp_create_transport_header(1, 1, 0, 0, 0))?;
        wr32(out, 4, mctp_create_nvdm_header(COT))?;
        wr16(out, 8, 2)?;
        wr16(out, 10, (COT_PACKET_BYTES - 8) as u16)?;
        wr64(out, 12, fmc_dma)?;
        // FRTS ends below the VGA and PMU reservations, aligned up to a 128 KiB WPR boundary.
        let granularity = super::gsp_boot::GH100_VGA_WORKSPACE_SIZE;
        let frts = super::ga10x_gsp::align_up(granularity + u64::from(pmu_bytes), granularity);
        wr64(out, 32, frts)?;
        wr32(out, 40, 1 << 20)?;
        copy(&mut out[44..92], self.hash);
        copy(&mut out[92..189], self.key);
        copy(&mut out[476..572], self.signature);
        wr64(out, 860, args_dma)
    }
}

fn distinct_pages(first: u64, second: u64) -> bool {
    first != second && (first | second) & 0xfff == 0
}

/// GSP_DMA_TARGET values for a system-memory descriptor in gspifpub.h.
#[repr(u32)]
pub enum SysmemDmaTarget {
    Coherent = 1,
    NonCoherent = 2,
}

/// Encode the 620.73.04 non-CC `GSP_FMC_BOOT_PARAMS` for normal GSP-RM startup.
pub fn boot_arguments(
    out: &mut [u8],
    wpr_dma: u64,
    libos_dma: u64,
    libos_target: SysmemDmaTarget,
) -> Result<()> {
    if out.len() != ARG_BYTES || !distinct_pages(wpr_dma, libos_dma) {
        return Err(Error::BadLayout);
    }
    zero(out);
    wr32(out, 0, u32::from_le_bytes(*b"FMC "))?;
    wr16(out, 4, ARG_BYTES as u16)?;
    wr32(out, 64, SysmemDmaTarget::Coherent as u32)?;
    wr32(
        out,
        68,
        core::mem::size_of::<super::gsp_boot::GspFwWprMeta>() as u32,
    )?;
    wr64(out, 72, wpr_dma)?;
    out[92] = 1; // bIsGspRmBoot
    wr32(out, 128, libos_target as u32)?;
    wr64(out, 136, libos_dma)
}

// R620 NV_THERM_I2CS_SCRATCH_FSP_BOOT_COMPLETE (GB202) and PFSP RM EMEM channel 0.
const SECURE_BOOT: u32 = 0x00ad_00bc;
const EMEM_CTRL: u32 = 0x008f_2ac0;
const EMEM_DATA: u32 = 0x008f_2ac4;
const CMD_HEAD: u32 = 0x008f_2c00;
const CMD_TAIL: u32 = 0x008f_2c04;
const MSG_HEAD: u32 = 0x008f_2c80;
const MSG_TAIL: u32 = 0x008f_2c84;
pub const FMC_ERROR: u32 = 0x0000_14dc; // NV_PBUS0_PRI_BASE + NV_PBUS_ZB_SW_SCRATCH(0x37)
const INVALID: NvStatus = NvStatus(0x25);
const TIMEOUT: NvStatus = NvStatus(0x65);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BootState {
    Idle,
    Submitted,
    Rejected(u32),
    Accepted,
    Booted,
}

fn read(io: &mut impl RegisterIo, reg: u32) -> core::result::Result<u32, NvStatus> {
    let value = io.read32(reg)?;
    if value == u32::MAX {
        return Err(NvStatus(0xf));
    }
    Ok(value)
}

fn wait<I: RegisterIo>(
    io: &mut I,
    sleep: &mut impl FnMut(),
    samples: u32,
    mut ready: impl FnMut(&mut I) -> core::result::Result<bool, NvStatus>,
) -> core::result::Result<(), NvStatus> {
    for _ in 0..samples {
        if ready(io)? {
            return Ok(());
        }
        sleep();
    }
    Err(TIMEOUT)
}

pub fn wait_for_secure_boot(
    io: &mut impl RegisterIo,
    mut sleep: impl FnMut(),
) -> core::result::Result<(), NvStatus> {
    wait(
        io,
        &mut sleep,
        5000,
        |io| Ok(read(io, SECURE_BOOT)? == 0xff),
    )
}

fn wait_for_empty(
    io: &mut impl RegisterIo,
    sleep: &mut impl FnMut(),
) -> core::result::Result<(), NvStatus> {
    wait(io, sleep, 1000, |io| {
        Ok(
            read(io, CMD_HEAD)? == read(io, CMD_TAIL)?
                && read(io, MSG_HEAD)? == read(io, MSG_TAIL)?,
        )
    })
}

/// Transfer a single word-padded command on the idle FSP channel. Return the
/// firmware status separately from a transport error, after acknowledging all reply words.
fn exchange(
    io: &mut impl RegisterIo,
    packet: &[u8],
    command: u8,
    submitting: impl FnOnce(),
    sleep: &mut impl FnMut(),
) -> core::result::Result<u32, NvStatus> {
    io.write32(EMEM_CTRL, 1 << 24)?;
    for &word in packet.as_chunks::<4>().0 {
        io.write32(EMEM_DATA, u32::from_le_bytes(word))?;
    }
    if read(io, EMEM_CTRL)? & 0xfffc != packet.len() as u32 {
        return Err(INVALID);
    }
    submitting();
    io.write32(CMD_TAIL, (packet.len() - 4) as u32)?;
    io.write32(CMD_HEAD, 0)?;
    wait(io, sleep, 5000, |io| {
        Ok(read(io, MSG_HEAD)? != read(io, MSG_TAIL)?)
    })?;
    let head = read(io, MSG_HEAD)?;
    let tail = read(io, MSG_TAIL)?;
    // R620's RM channel has 1 KiB. TAIL points at the last DWORD and
    // the EMEM channel address always starts at zero, independent of HEAD.
    let length = tail
        .checked_sub(head)
        .and_then(|offset| offset.checked_add(4))
        .ok_or(INVALID)?;
    if length > 1024 || (head | tail) & 3 != 0 {
        return Err(INVALID);
    }
    io.write32(EMEM_CTRL, 1 << 25)?;
    let mut reply = [0; 5];
    for i in 0..length / 4 {
        let word = io.read32(EMEM_DATA)?;
        if let Some(slot) = reply.get_mut(i as usize) {
            *slot = word;
        }
    }
    let cursor = read(io, EMEM_CTRL)? & 0xfffc;
    io.write32(MSG_TAIL, head)?;
    io.write32(MSG_HEAD, head)?;
    if cursor != length
        || length < 20
        || reply[0] & 0xc000_0000 != 0xc000_0000
        || reply[1] & !0x80 != mctp_create_nvdm_header(RESPONSE)
        || reply[3] != u32::from(command)
    {
        return Err(INVALID);
    }
    Ok(reply[4])
}

#[derive(Clone, Copy)]
pub enum ClockBoost {
    Query,
    Enable,
    Disable,
}

/// R620 kfspCheckForClockBoostCapability_GB100 and kfspSendClockBoostRpc_GB100.
/// The one-byte submessage follows both MCTP headers and is word-padded in EMEM.
pub fn clock_boost_command(
    io: &mut impl RegisterIo,
    request: ClockBoost,
    mut sleep: impl FnMut(),
) -> core::result::Result<u32, NvStatus> {
    const CAPS_QUERY: u8 = 0x16;
    const CLOCK_BOOST: u8 = 0x20;
    let (command, submessage) = match request {
        ClockBoost::Query => (CAPS_QUERY, CLOCK_BOOST),
        ClockBoost::Enable => (CLOCK_BOOST, 1),
        ClockBoost::Disable => (CLOCK_BOOST, 0),
    };
    let mut packet = [0u8; 12];
    packet[..4].copy_from_slice(&mctp_create_transport_header(1, 1, 0, 0, 0).to_le_bytes());
    packet[4..8].copy_from_slice(&mctp_create_nvdm_header(command).to_le_bytes());
    packet[8] = submessage;
    wait_for_empty(io, &mut sleep)?;
    exchange(io, &packet, command, || {}, &mut sleep)
}

/// The device may read both DMA buffers as soon as QUEUE_TAIL is written. Keep
/// that state even when writing QUEUE_HEAD or receiving the response fails.
pub fn launch(
    io: &mut impl RegisterIo,
    packet: &[u8],
    args_dma: u64,
    state: &mut BootState,
    mut sleep: impl FnMut(),
) -> core::result::Result<(), NvStatus> {
    use super::gsp_boot::{
        poll_gh100_bcr_boot_done,
        riscv_reg::{NV_PGSP_FALCON_HWCFG2, NV_PGSP_FALCON_MAILBOX0},
    };
    if *state != BootState::Idle
        || packet.len() != COT_PACKET_BYTES
        || super::ga10x_gsp::rd64(packet, 860).ok() != Some(args_dma)
    {
        return Err(NvStatus::INVALID_ARGUMENT);
    }
    wait_for_secure_boot(io, &mut sleep)?;
    wait_for_empty(io, &mut sleep)?;
    io.write32(FMC_ERROR, 0)?;
    let status = exchange(
        io,
        packet,
        COT,
        || *state = BootState::Submitted,
        &mut sleep,
    )?;
    if status != 0 {
        *state = BootState::Rejected(status);
        return Err(INVALID);
    }
    *state = BootState::Accepted;
    wait(io, &mut sleep, 5000, |io| {
        let status = read(io, NV_PGSP_FALCON_HWCFG2)?;
        Ok(status != 0 && status & 0xffff_ff00 != 0xbadf_4100)
    })?;
    for _ in 0..5000 {
        if poll_gh100_bcr_boot_done(io, args_dma)? {
            if read(io, FMC_ERROR)? != 0 || read(io, NV_PGSP_FALCON_MAILBOX0)? != 0 {
                return Err(NvStatus(0x55)); // NV_ERR_NOT_READY
            }
            *state = BootState::Booted;
            return Ok(());
        }
        sleep();
    }
    Err(TIMEOUT)
}

/// R620 kgspBootstrap_GH100 publishes the signed RM boot descriptor's
/// appVersion after lockdown releases, then checks kflcnIsRiscvActive_GA102.
pub fn publish_boot_version(
    io: &mut impl RegisterIo,
    app_version: u32,
) -> core::result::Result<(), NvStatus> {
    use super::gsp_boot::riscv_reg::{NV_PGSP_FALCON_OS, NV_PRISCV_RISCV_CPUCTL};
    io.write32(NV_PGSP_FALCON_OS, app_version)?;
    let control = read(io, NV_PRISCV_RISCV_CPUCTL)?;
    if control & 0xffff_0000 == 0xbadf_0000 || control & (1 << 7) == 0 {
        return Err(NvStatus(0x55)); // NV_ERR_NOT_READY
    }
    Ok(())
}

/// GSP-RM can request CPU work while suspending. ACR/FMC may keep using
/// system memory after the suspend interrupt, until the RISC-V core halts.
pub fn wait_for_shutdown(
    io: &mut impl RegisterIo,
    suspend_requested: bool,
    mut process_message: impl FnMut() -> core::result::Result<(), NvStatus>,
    mut sleep: impl FnMut(),
) -> core::result::Result<(), NvStatus> {
    use super::gsp_boot::riscv_reg::{NV_PGSP_FALCON_MAILBOX0, NV_PRISCV_RISCV_CPUCTL};
    let readable = |v: u32| v & 0xffff_0000 != 0xbadf_0000;
    if suspend_requested {
        wait(io, &mut sleep, 5000, |io| {
            let value = read(io, NV_PGSP_FALCON_MAILBOX0)?;
            if readable(value) && value & 0x8000_0000 != 0 {
                return Ok(true);
            }
            process_message()?;
            Ok(false)
        })?;
    }
    wait(io, &mut sleep, 5000, |io| {
        let value = read(io, NV_PRISCV_RISCV_CPUCTL)?;
        Ok(readable(value) && value & (1 << 4) != 0)
    })
}
