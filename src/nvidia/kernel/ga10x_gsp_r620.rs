//! R620 message queues use the GSP's hardware head/tail registers and a native GMCAPI startup.
use super::*;
use core::sync::atomic::{fence, Ordering};
use nv_rs_core::gpu::registers::RegisterIo;
use nv_rs_core::gpu::{gmcapi, gsp_rpc};

pub(super) struct QueueState {
    tx: u32,
    rx: u32,
    status: msgq_v2::StatusQueue,
}

enum Incoming {
    PreviouslyConsumed,
    Rpc(fw::RpcReply),
    Gmc {
        command: u32,
        sequence: u64,
        status: u32,
        payload: usize,
    },
}

unsafe extern "C" {
    fn nv_rs_pci_gpu_id(pci: *mut c_void) -> u32;
    fn nv_rs_dyn_bar1_p2p() -> bool;
    fn nv_rs_unpriv_profiling() -> bool;
    fn nv_rs_disable_ecc() -> bool;
}

impl Ga10xGsp {
    pub(super) fn load_r620_ucodes(&mut self) -> Result<(), i32> {
        let path = self.fw_release.gb20x_ucodes_path().ok_or(EINVAL)?;
        let blob = unsafe { crate::gsp_bringup::LoadedGspFirmware::request_path(self.pci, path) }?;
        let bytes = blob.bytes();
        let (entries, fingerprint) =
            nv_rs_core::gpu::gsp_image::ucodes_header(bytes).ok_or(EINVAL)?;
        let scratch = unsafe { core::slice::from_raw_parts_mut(self.elem, fw::MAX_ELEMENT_BYTES) };
        stage_radix3(
            &mut self.dma,
            &mut self.ucodes_radix3,
            &mut self.ucodes_runs,
            bytes,
            scratch,
        )?;
        self.ucodes_len = bytes.len() as u64;
        self.note(
            b"R620 external microcode (radix3 DMA, bytes, entries, fingerprint)\0",
            self.ucodes_radix3.addr(),
            self.ucodes_len,
            u64::from(entries),
            fingerprint,
        );
        Ok(())
    }

    pub(super) fn release_r620_ucodes(&mut self) {
        self.ucodes_radix3.free(&mut self.dma);
        for run in &mut self.ucodes_runs {
            run.free(&mut self.dma);
        }
        self.ucodes_len = 0;
    }

    pub(crate) fn boot_static_info(&self) -> Option<fw::StaticInfo> {
        self.r620_static_info
    }

    pub(super) fn set_gb206_boot_time(&self) -> Result<(), i32> {
        use nv_rs_core::gpu::{gb20x_fsp, timer::init::set_gb206_system_time};
        let mut io = PciRegIo(self.pci);
        if let Err(status) = gb20x_fsp::wait_for_secure_boot(&mut io, || sleep_us(1000)) {
            self.error(
                b"FSP boot readiness failed (status)\0",
                status.0.into(), 0, 0, 0,
            );
            return Err(if status.0 == 0x65 { ETIMEDOUT } else { EIO });
        }
        let time = crate::clock::LinuxClock.system_time();
        // kgspInitRm_IMPL continues even if the timer offset cannot be set.
        match set_gb206_system_time(&mut io, time) {
            Ok(offset) => self.note(b"GB206 system timer offset (ns)\0", offset, 0, 0, 0),
            Err(status) => self.note(
                b"GB206 system timer unavailable (status)\0",
                status.0.into(), 0, 0, 0,
            ),
        }
        Ok(())
    }

    pub(super) fn init_r620_queues(&mut self) -> Result<(), i32> {
        let dma = self.shm.addr();
        let elem = unsafe { core::slice::from_raw_parts_mut(self.elem, fw::MAX_ELEMENT_BYTES) };
        let headers = &mut elem[..msgq_v2::PAGE * 2];
        fw::zero(headers);
        msgq_v2::write_headers(headers, dma).map_err(fw_errno)?;
        self.shm.write(&mut self.dma, 0, headers)?;
        let rmargs = &mut elem[..msgq_v2::PAGE];
        fw::zero(rmargs);
        let gpu_id = unsafe { nv_rs_pci_gpu_id(self.pci) };
        let instance = unsafe { crate::rmapi_node::minor_of_gpu_id(gpu_id) }.ok_or(ENODEV)?;
        msgq_v2::write_rm_args(
            rmargs,
            dma,
            instance,
            self.wpr.paging_config & (1 << 5) == 0,
            self.ucodes_radix3.addr(),
            self.ucodes_len,
        )
        .map_err(fw_errno)?;
        msgq_v2::write_rm_state_monitor(
            rmargs,
            self.rm_state_monitor.live.then(|| self.rm_state_monitor.addr()),
        )
        .map_err(fw_errno)?;
        self.rmargs.write(&mut self.dma, 0, rmargs)?;
        self.check_r620_boot_dma()?;
        self.r620_queue = QueueState {
            tx: 0,
            rx: 0,
            status: msgq_v2::StatusQueue { first: 0, count: 0 },
        };
        fence(Ordering::Release);
        PciRegIo(self.pci)
            .write32(gsp_rpc::NV_PGSP_QUEUE_HEAD_0, 0)
            .map_err(|_| EIO)?;
        self.note(
            b"R620 queues (DMA, command bytes, status bytes, GPU instance)\0",
            dma,
            msgq_v2::CMD_BYTES as u64,
            msgq_v2::STATUS_BYTES as u64,
            instance.into(),
        );
        Ok(())
    }

    /// Walk the LibOS RMARGS pointer and the command/status PTEs from the coherent DMA
    /// allocations. This also identifies a corrupt handoff before FSP owns any of the memory.
    #[inline(never)]
    fn check_r620_boot_dma(&mut self) -> Result<(), i32> {
        let mut region = [0; fw::LIBOS_ARG_BYTES];
        let offset = (fw::GB20X_R620_LOGS.len() * fw::LIBOS_ARG_BYTES) as u64;
        self.libos.read(&mut self.dma, offset, &mut region)?;
        let rmargs = fw::rd64(&region, 8).map_err(fw_errno)?;
        if fw::rd64(&region, 0).map_err(fw_errno)? != fw::libos_id8(b"RMARGS")
            || rmargs != self.rmargs.addr()
            || fw::rd64(&region, 16).map_err(fw_errno)? != GSP_PAGE
        {
            return Err(EIO);
        }
        let scratch = unsafe { core::slice::from_raw_parts_mut(self.elem, msgq_v2::PAGE + 200) };
        let (ptes, args) = scratch.split_at_mut(msgq_v2::PAGE);
        self.rmargs.read(&mut self.dma, 0, args)?;
        self.shm.read(&mut self.dma, 0, ptes)?;
        let (cmd, status) = msgq_v2::queue_header_addresses(args, ptes).map_err(fw_errno)?;
        let ucodes = fw::rd64(args, 152).map_err(fw_errno)?;
        let bytes = fw::rd64(args, 160).map_err(fw_errno)?;
        self.note(
            b"R620 boot DMA readback (RMARGS, command, status, external radix3)\0",
            rmargs,
            cmd,
            status,
            ucodes,
        );
        if cmd != self.shm.addr() + msgq_v2::CMD_OFFSET as u64
            || status != self.shm.addr() + msgq_v2::STATUS_OFFSET as u64
            || ucodes != self.ucodes_radix3.addr()
            || bytes != self.ucodes_len
        {
            return Err(EIO);
        }
        let mut header = [0; 32];
        self.shm
            .read(&mut self.dma, msgq_v2::CMD_OFFSET as u64, &mut header)?;
        if fw::rd16(&header, 0).map_err(fw_errno)? != 2
            || fw::rd32(&header, 4).map_err(fw_errno)? != msgq_v2::CMD_BYTES as u32
            || fw::rd32(&header, 12).map_err(fw_errno)? != msgq_v2::CMD_COUNT
        {
            return Err(EIO);
        }
        Ok(())
    }

    pub(super) fn send_v2_element(&mut self, len: usize) -> Result<(), i32> {
        let pages = len.div_ceil(msgq_v2::PAGE) as u32;
        if len == 0 || len > msgq_v2::MAX_MESSAGE {
            return Err(E2BIG);
        }
        let head = self.r620_queue.tx;
        let mut regs = PciRegIo(self.pci);
        let end = now_ns() + 1_000_000_000;
        loop {
            let tail = regs.read32(gsp_rpc::NV_PGSP_CMDQ_TAIL_0).map_err(|_| EIO)?;
            let used = msgq_v2::queued(head, tail, msgq_v2::CMD_COUNT).map_err(fw_errno)?;
            if pages <= msgq_v2::CMD_COUNT - used {
                break;
            }
            if now_ns() >= end {
                return Err(ETIMEDOUT);
            }
            sleep_us(100);
        }
        fence(Ordering::Acquire);
        let elem = unsafe { core::slice::from_raw_parts(self.elem, len) };
        for (i, chunk) in elem.chunks(msgq_v2::PAGE).enumerate() {
            let slot = head.wrapping_add(i as u32) % msgq_v2::CMD_COUNT;
            let off = msgq_v2::CMD_OFFSET + (1 + slot as usize) * msgq_v2::PAGE;
            self.shm.write(&mut self.dma, off as u64, chunk)?;
        }
        let next = head.wrapping_add(pages);
        fence(Ordering::Release);
        regs.write32(gsp_rpc::NV_PGSP_QUEUE_HEAD_0, next)
            .map_err(|_| EIO)?;
        self.r620_queue.tx = next;
        Ok(())
    }

    /// Decode the first postmortem publication after the firmware has advertised our page.
    #[inline(never)]
    fn collect_r620_crashcat(&mut self) -> Result<(), i32> {
        use nv_rs_core::gpu::crashcat::{
            accept_gb206_group_a, decode_crashcat_packet, v1_packet, CrashCatCause,
        };
        use nv_rs_core::gpu::gsp_transport::{
            GSP_CRASH_REPORT_BYTES, NV_PGSP_FALCON_MAILBOX0, NV_PGSP_FALCON_MAILBOX1,
        };
        if !self.crash_report.live
            || self.wpr.size_of_crash_report as u64 != GSP_CRASH_REPORT_BYTES
            || self.rd(0x590) != 0
        {
            return Ok(());
        }
        let mut regs = PciRegIo(self.pci);
        if !accept_gb206_group_a(&mut regs, self.crash_report.addr()).map_err(|_| EINVAL)? {
            return Ok(());
        }
        let end = now_ns() + 100_000_000;
        let put = loop {
            let put = regs.read32(NV_PGSP_FALCON_MAILBOX0).map_err(|_| EIO)?;
            if put != 0 {
                break put;
            }
            if now_ns() >= end {
                return Err(ETIMEDOUT);
            }
            sleep_us(1000);
        };
        // Accepting group A initialized GET to zero, so this first publication cannot wrap.
        let get = regs.read32(NV_PGSP_FALCON_MAILBOX1).map_err(|_| EIO)?;
        if get != 0 || u64::from(put) >= GSP_CRASH_REPORT_BYTES || put & 7 != 0 {
            return Err(EINVAL);
        }
        fence(Ordering::Acquire);
        let capture = unsafe { core::slice::from_raw_parts_mut(self.elem, put as usize) };
        self.crash_report.read(&mut self.dma, 0, capture)?;
        let mut unread: &[u8] = capture;
        let mut decoded = true;
        while !unread.is_empty() {
            let Ok((kind, size)) = v1_packet(unread) else {
                decoded = false;
                break;
            };
            let packet = &unread[..size];
            let q = |offset| fw::rd64(packet, offset).unwrap_or(0);
            match (kind, size) {
                (0, 64) => {
                    self.error(
                        b"R620 CrashCat report (implementer, reporter ID, source ID, cause)\0",
                        q(8),
                        q(16),
                        q(32),
                        q(40),
                    );
                    if let Ok(report) = decode_crashcat_packet(packet) {
                        let message: &'static [u8] = match report.cause {
                            CrashCatCause::Panic => {
                                b"LibOS 3 panic (task, reason, PC, source data)\0"
                            }
                            CrashCatCause::Exception => {
                                b"LibOS 3 exception (task, cause, PC, source data)\0"
                            }
                            CrashCatCause::Timeout => {
                                b"LibOS 3 timeout (task, reason, PC, source data)\0"
                            }
                            CrashCatCause::Watchdog => {
                                b"LibOS 3 watchdog (task, reason, PC, source data)\0"
                            }
                            CrashCatCause::Unknown => {
                                b"LibOS 3 unknown cause (task, reason, PC, source data)\0"
                            }
                        };
                        self.error(
                            message,
                            u64::from(report.task_id),
                            report.trap_cause,
                            report.faulting_pc,
                            q(56),
                        );
                    } else {
                        self.error(
                            b"R620 CrashCat report (PC, source data, reporter data, bytes)\0",
                            q(48),
                            q(56),
                            q(24),
                            u64::from(put),
                        );
                    }
                }
                (1, 64) => self.error(
                    b"R620 CrashCat CSR (cause, EPC, trap value, status)\0",
                    q(48),
                    q(32),
                    q(40),
                    q(8),
                ),
                _ => self.note(
                    b"R620 CrashCat packet (type, bytes)\0",
                    u64::from(kind),
                    size as u64,
                    0,
                    0,
                ),
            }
            unread = &unread[size..];
        }
        // NVIDIA also retires a malformed publication to avoid repeating an invalid report.
        regs.write32(NV_PGSP_FALCON_MAILBOX1, put)
            .map_err(|_| EIO)?;
        if decoded {
            Ok(())
        } else {
            Err(EINVAL)
        }
    }

    /// GspStatusQueueInit waits for the firmware's own msgqTxCreate before sending GSP_INIT.
    fn link_r620_status(&mut self) -> Result<(), i32> {
        let end = now_ns() + 4_000_000_000;
        let mut header = [0; 32];
        loop {
            fence(Ordering::Acquire);
            self.shm
                .read(&mut self.dma, msgq_v2::STATUS_OFFSET as u64, &mut header)?;
            if let Ok(queue) = msgq_v2::StatusQueue::link(&header) {
                PciRegIo(self.pci)
                    .write32(gsp_rpc::NV_PGSP_MSGQ_TAIL_0, 0)
                    .map_err(|_| EIO)?;
                self.r620_queue.status = queue;
                return Ok(());
            }
            if now_ns() >= end {
                self.log_r620_firmware_state();
                if let Err(e) = self.collect_r620_crashcat() {
                    self.error(b"R620 CrashCat collection failed (errno)\0", i64::from(e) as u64, 0, 0, 0);
                }
                if let Err(e) = self.check_r620_boot_dma() {
                    self.error(
                        b"R620 queue handoff readback changed (errno)\0",
                        i64::from(e) as u64,
                        0,
                        0,
                        0,
                    );
                }
                let (cmd, stat) = self.r620_cursors();
                self.error(b"R620 queue link (command tail|head, status tail|head, expected status DMA, RMARGS DMA)\0",
                    cmd, stat, self.shm.addr() + msgq_v2::STATUS_OFFSET as u64, self.rmargs.addr());
                self.error(
                    b"R620 status queue link timed out (major, bytes, data offset, slots)\0",
                    u64::from(fw::rd16(&header, 0).unwrap_or(0)),
                    u64::from(fw::rd32(&header, 4).unwrap_or(0)),
                    u64::from(fw::rd32(&header, 16).unwrap_or(0)),
                    u64::from(fw::rd32(&header, 12).unwrap_or(0)),
                );
                return Err(ETIMEDOUT);
            }
            sleep_us(1000);
        }
    }

    fn recv_v2(&mut self, timeout_us: u64) -> Result<Option<Incoming>, i32> {
        const PREFIX: usize = gsp_rpc::MSG_ELEM_HDR_620_NO_ENC;
        let end = now_ns().saturating_add(timeout_us.saturating_mul(1000));
        let mut regs = PciRegIo(self.pci);
        let tail = self.r620_queue.rx;
        let used = loop {
            let head = regs
                .read32(gsp_rpc::NV_PGSP_QUEUE_TAIL_0)
                .map_err(|_| EIO)?;
            if head != tail {
                fence(Ordering::Acquire);
                break msgq_v2::queued(head, tail, self.r620_queue.status.count)
                    .map_err(fw_errno)?;
            }
            if now_ns() >= end {
                return Ok(None);
            }
            sleep_us(100);
        };
        let queue = self.r620_queue.status;
        let slot_offset = |i: u32| {
            (msgq_v2::STATUS_OFFSET
                + queue.first as usize
                + (tail.wrapping_add(i) % queue.count) as usize * msgq_v2::PAGE) as u64
        };
        let mut prefix = [0; PREFIX];
        self.shm.read(&mut self.dma, slot_offset(0), &mut prefix)?;
        let (ty, len) = msgq_v2::prefix(&prefix).map_err(fw_errno)?;
        let pages = len.div_ceil(msgq_v2::PAGE) as u32;
        // msgqTxSubmitBuffers publishes all slots in one store.
        if pages > used {
            return Err(EIO);
        }
        if fw::rd32(&prefix, 0).map_err(fw_errno)? == gsp_rpc::MCTP_MAGIC_SEEN {
            self.ack_status(tail.wrapping_add(pages))?;
            return Ok(Some(Incoming::PreviouslyConsumed));
        }
        let elem = unsafe { core::slice::from_raw_parts_mut(self.elem, len - PREFIX) };
        let mut at = 0;
        for i in 0..pages {
            let skip = if i == 0 { PREFIX } else { 0 };
            let n = (msgq_v2::PAGE - skip).min(elem.len() - at);
            self.shm.read(
                &mut self.dma,
                slot_offset(i) + skip as u64,
                &mut elem[at..at + n],
            )?;
            at += n;
        }
        let received = if ty == gsp_rpc::NVDM_TYPE_RM_RPC {
            let hdr = gsp_rpc::RpcHeader::decode(elem).map_err(|_| EIO)?;
            if hdr.length as usize != elem.len() {
                return Err(EIO);
            }
            Incoming::Rpc(fw::RpcReply::parse(elem).map_err(fw_errno)?)
        } else {
            let m = gmcapi::parse_message(elem).map_err(fw_errno)?;
            if m.payload.len() + gmcapi::HEADER_BYTES != elem.len() {
                return Err(EIO);
            }
            Incoming::Gmc {
                command: m.command,
                sequence: m.sequence,
                status: m.union_field,
                payload: m.payload.len(),
            }
        };
        self.shm.write(
            &mut self.dma,
            slot_offset(0),
            &gsp_rpc::MCTP_MAGIC_SEEN.to_le_bytes(),
        )?;
        self.ack_status(tail.wrapping_add(pages))?;
        Ok(Some(received))
    }

    fn ack_status(&mut self, next: u32) -> Result<(), i32> {
        fence(Ordering::SeqCst);
        PciRegIo(self.pci)
            .write32(gsp_rpc::NV_PGSP_MSGQ_TAIL_0, next)
            .map_err(|_| EIO)?;
        self.r620_queue.rx = next;
        Ok(())
    }

    pub(super) fn r620_cursors(&self) -> (u64, u64) {
        let mut regs = PciRegIo(self.pci);
        let mut reg = |addr| u64::from(regs.read32(addr).unwrap_or(u32::MAX));
        (
            reg(gsp_rpc::NV_PGSP_CMDQ_TAIL_0) << 32 | reg(gsp_rpc::NV_PGSP_QUEUE_HEAD_0),
            reg(gsp_rpc::NV_PGSP_MSGQ_TAIL_0) << 32 | reg(gsp_rpc::NV_PGSP_QUEUE_TAIL_0),
        )
    }

    fn other_gmc(&self, command: u32, sequence: u64, status: u32, payload: usize) {
        self.note(
            b"R620 unsolicited GMCAPI (command, sequence, status, bytes)\0",
            command.into(),
            sequence,
            status.into(),
            payload as u64,
        );
    }

    pub(super) fn recv_v2_rpc(&mut self, timeout_us: u64) -> Result<Option<fw::RpcReply>, i32> {
        // The RM caller owns its overall deadline and may retry after an unrelated message.
        match self.recv_v2(timeout_us)? {
            Some(Incoming::Rpc(reply)) => Ok(Some(reply)),
            Some(Incoming::Gmc {
                command,
                sequence,
                status,
                payload,
            }) => {
                self.other_gmc(command, sequence, status, payload);
                Ok(None)
            }
            Some(Incoming::PreviouslyConsumed) | None => Ok(None),
        }
    }

    fn submit_gmc(&mut self, command: u32, body: &[u8], max_reply: u32) -> Result<u64, i32> {
        let seq = self.rpc_seq;
        self.rpc_seq = seq.wrapping_add(1);
        let elem = unsafe { core::slice::from_raw_parts_mut(self.elem, fw::MAX_ELEMENT_BYTES) };
        let n = msgq_v2::frame_gmc(elem, command, seq.into(), max_reply, body).map_err(fw_errno)?;
        self.send_v2_element(n)?;
        Ok(seq.into())
    }

    pub(super) fn gmc_suspend(&mut self) -> Result<(), i32> {
        self.submit_gmc(gmcapi::CMD_GSP_SUSPEND, &0u64.to_le_bytes(), 0)?;
        Ok(())
    }

    fn gmc_request(&mut self, command: u32, body: &[u8], reply: &mut [u8]) -> Result<usize, i32> {
        let seq = self.submit_gmc(command, body, reply.len().try_into().map_err(|_| E2BIG)?)?;
        let end = now_ns() + INIT_DONE_TIMEOUT_MS * 1_000_000;
        loop {
            let left = end.saturating_sub(now_ns()) / 1000;
            if left == 0 {
                return Err(ETIMEDOUT);
            }
            match self.recv_v2(left)? {
                Some(Incoming::PreviouslyConsumed) => continue,
                Some(Incoming::Rpc(m)) => {
                    self.event(&m)?;
                }
                Some(Incoming::Gmc {
                    command: cmd,
                    sequence,
                    status,
                    payload,
                }) => {
                    if !gmcapi::is_response(cmd)
                        || gmcapi::command_id(cmd) != command
                        || sequence != seq
                    {
                        self.other_gmc(cmd, sequence, status, payload);
                        continue;
                    }
                    self.note(
                        b"R620 GMCAPI reply (command, sequence, status, bytes)\0",
                        cmd.into(),
                        seq,
                        status.into(),
                        payload as u64,
                    );
                    if status != 0 {
                        return Err(EREMOTEIO);
                    }
                    if payload > reply.len() {
                        return Err(E2BIG);
                    }
                    let data = unsafe {
                        core::slice::from_raw_parts(self.elem.add(gmcapi::HEADER_BYTES), payload)
                    };
                    fw::copy(&mut reply[..payload], data);
                    return Ok(payload);
                }
                None => return Err(ETIMEDOUT),
            }
        }
    }

    #[inline(never)]
    pub(super) fn init_gmc(&mut self, release: GspFwRelease) -> Result<(), i32> {
        self.link_r620_status()?;
        self.running = true;
        let mut pci = PciInfo::default();
        if unsafe { nv_rs_ga10x_pci_info(self.pci, &mut pci) } != 0 {
            return Err(ENODEV);
        }
        let driver_changelist = match release {
            GspFwRelease::V620_73_04 => 39_357_056,
            GspFwRelease::V620_70_06 => 39_260_241,
            _ => return Err(EINVAL),
        };
        let si = gmcapi::SystemInfo {
            pci_device_id: u32::from(pci.device) << 16 | u32::from(pci.vendor),
            pci_sub_device_id: u32::from(pci.subsystem_device) << 16
                | u32::from(pci.subsystem_vendor),
            pci_revision_id: pci.revision.into(),
            gpu_phys_addr: pci.bar[0],
            gpu_phys_fb_addr: pci.bar[1],
            gpu_phys_inst_addr: pci.bar[3],
            gpu_phys_io_addr: if pci.io_bars & (1 << 5) != 0 {
                pci.bar[5]
            } else {
                0
            },
            domain_bus_device_func: u64::from(pci.domain) << 32
                | u64::from(pci.dev_id & 0xff00)
                | u64::from((pci.dev_id >> 3) & 0x1f),
            host_arch: if cfg!(target_arch = "x86_64") {
                gmcapi::host_arch::X86_64
            } else if cfg!(target_arch = "aarch64") {
                gmcapi::host_arch::AARCH64
            } else {
                return Err(EOPNOTSUPP);
            },
            host_os_type: gmcapi::host_os_type::UNIX,
            pci_config_mirror: Some(fw::pci_config_mirror_for_family(self.fw_family)),
            max_user_va: pci.max_user_va,
            host_page_size: pci.page_size.try_into().map_err(|_| EINVAL)?,
            timeout_us_vgpu: 1_800_000,
            timeout_us_graphics_mode: 4_000_000,
            timeout_us_compute_mode: 30_000_000,
            pcie_flags: u64::from(pci.behind_bridge != 0) * gmcapi::pcie_flags::GPU_BEHIND_BRIDGE
                | u64::from(pci.flr_supported != 0) * gmcapi::pcie_flags::FLR_SUPPORTED
                | u64::from(pci.bar0_64b != 0) * gmcapi::pcie_flags::BAR0_64BIT,
            platform_flags: u64::from(pci.is_passthru != 0) * gmcapi::platform_flags::IS_PASSTHRU
                | u64::from(pci.is_primary != 0) * gmcapi::platform_flags::IS_PRIMARY,
            feature_flags: gmcapi::feature_flags::DEFAULT_CHANNEL_INTERLEAVED_SCHED,
            driver_name: b"nvdriver",
            driver_version: release.fw_version().as_bytes(),
            driver_changelist,
            ..Default::default()
        };
        let mut request = Bytes::zeroed(msgq_v2::MAX_MESSAGE)?;
        let (prefix, words, suffix) = unsafe { request.get().align_to_mut::<u64>() };
        if !prefix.is_empty() || !suffix.is_empty() {
            return Err(EINVAL);
        }
        let platform = gmcapi::PciPlatform {
            device_control2: pci.device_control2,
            link_cap: pci.link_cap,
            // PCIe Device Capabilities 2 bit 7/8/9: 32-bit, 64-bit, 128-bit completer.
            completer_mask: ((pci.device_cap2 >> 7) & 1) * 0x15
                | ((pci.device_cap2 >> 8) & 1) * 0x2a
                | ((pci.device_cap2 >> 9) & 1) * 0x40,
            hypervisor: pci.hypervisor.into(),
            virtual_config: pci.virtual_config.into(),
        };
        let cfg = gsp_rpc::GspUnlockRegistryConfig {
            enable_resizable_bar: true,
            enable_dyn_bar1_p2p: unsafe { nv_rs_dyn_bar1_p2p() },
            unpriv_profiling: unsafe { nv_rs_unpriv_profiling() },
            disable_ecc: unsafe { nv_rs_disable_ecc() },
        };
        let n = gmcapi::encode_runtime_system_info(&si, &platform, cfg, words);
        if n > words.len() {
            return Err(E2BIG);
        }
        let mut reply = Bytes::zeroed(gmcapi::STATIC_INFO_MAX_BYTES as usize)?;
        self.note(
            b"R620 GMCAPI init (system words, PCI ID, data DMA, queue TX)\0",
            n as u64,
            si.pci_device_id.into(),
            self.shm.addr(),
            self.r620_queue.tx.into(),
        );
        let size = self
            .gmc_request(gmcapi::CMD_GSP_INIT, &request.get()[..n * 8], reply.get())
            .map_err(|e| {
                let (cmd, stat) = self.r620_cursors();
                self.error(
                    b"R620 GSP_INIT failed (errno, command tail|head, status tail|head)\0",
                    i64::from(e) as u64,
                    cmd,
                    stat,
                    0,
                );
                e
            })?;
        if size == 0 || size % 8 != 0 {
            return Err(EIO);
        }
        let (prefix, words, suffix) = unsafe { reply.get()[..size].align_to::<u64>() };
        if !prefix.is_empty() || !suffix.is_empty() {
            return Err(EINVAL);
        }
        let mut regions = unsafe { Heap::<[gmcapi::FbRegion; 16]>::zeroed() }.ok_or(ENOMEM)?;
        let bound = self.layout.fb_size;
        let info = gmcapi::runtime_static_info(words, bound, regions.get()).map_err(fw_errno)?;
        self.note(
            b"R620 GSP-RM initialized (FB bytes, heap base, inclusive limit, RM client)\0",
            info.fb_length,
            info.heap_base,
            info.heap_limit,
            info.client.into(),
        );
        self.r620_static_info = Some(info);
        // R620 kgspSendInitRpcs drops pExternalBindata after a validated boot response.
        self.release_r620_ucodes();
        Ok(())
    }
}
