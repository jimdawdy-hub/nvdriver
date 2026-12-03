# VM104 build 6 native CUDA wait

The stock 615.71.09 driver completed the native computation independently on both RTX 5060 Ti cards. Build `953fede` loaded the signed R620 firmware on the second card and timed out in the native CUDA test with P2P switched off. The timeout was exit 124. [Build 6 measurements](gb206-boot6-physical.json)

| Native capture | Captured requests | `MC_SERVICE_INTERRUPTS` requests | Firmware replies to those requests |
| --- | ---: | ---: | ---: |
| Stock, first card | 656 | 0 | — |
| Stock, second card | 656 | 0 | — |
| Build 6, second card | 402 | 88 | 88 successes |

Every interrupt-service request asked for all engines (`0xffffffff`). The first and last firmware replies were 87.318 seconds apart. The replacement driver checked the file's ownership of the client, forwarded each four-byte request to signed GSP-RM on the selected subdevice, and logged the returned status. The later legacy service branch in `rmapi_node.rs` was outside the executed path. [Build 6 measurements](gb206-boot6-physical.json) · [NVIDIA interrupt-control implementation](https://github.com/NVIDIA/open-gpu-kernel-modules/blob/a4b95f6a2db0bba10ccaccef79190a3c18dcf14a/src/nvidia/src/kernel/gpu/intr/intr.c#L190)

The one-second profile captured 49 samples of the native CUDA process. Its driver library was `libcuda.so.615.71.09` with SHA-256 `85a8cc8cf00419ceb295ec62c481d05b4cdbdab10f25c5375d6d24bdbe00b4d9`. Library-relative offsets distinguish two operations in the wait loop.

- At `0x1344f90`, the wait dispatch calls `0x45e580` for the requested sequence. When the cached sequence is behind, `0x45e607` reads a 32-bit value from shared memory. The surrounding instructions extend the value across wraparound and compare it with the request. The profile sampled both the dispatch and this read path.
- At `0x27f170` through `0x27f1a8`, a separate check in the same loop copies the documented 16-byte `NvNotification` layout and tests the information and status fields of each channel. The code skips a clear entry. This is consistent with checking for a channel error while waiting. [NVIDIA notification layout](https://github.com/NVIDIA/open-gpu-kernel-modules/blob/a4b95f6a2db0bba10ccaccef79190a3c18dcf14a/src/common/sdk/nvidia/inc/nvgputypes.h#L57)

Both drivers registered events for graphics engine 0 and copy engines 4 and 7 before the wait. The build 6 initialization log prints copy-engine slots 2 and 3, so their missing-vector markers provide no evidence about the two copy engines the workload used. The guest interrupt handler armed successfully. This capture has no final per-engine interrupt counts and no kernel-reported GPU fault. [NVIDIA notifier indices](https://github.com/NVIDIA/open-gpu-kernel-modules/blob/a4b95f6a2db0bba10ccaccef79190a3c18dcf14a/src/common/sdk/nvidia/inc/class/cl2080_notification.h#L60)

The CPU can observe completion through the shared counter while actively polling. This trial establishes that normal GPU work had yet to produce a completion visible to CUDA. It leaves open where progress stopped between channel submission, GPU execution, and the CPU-visible update.

The tested Blackwell channel class, `0xc96f`, publishes the producer index `GPPut` at offset `0x8c` in the client mapping. NVIDIA marks the preceding word as ignored. The hardware stores the consumer index `GP_GET` in the channel’s internal state. Reading offset `0x88` from the client mapping would therefore provide no measure of GPU progress. The R615 and R620 headers agree. [R615 channel map](https://github.com/NVIDIA/open-gpu-kernel-modules/blob/61dcc93722ecb418bb5f2e00923f05b4b8051dd1/src/common/sdk/nvidia/inc/class/clc96f.h#L29) · [R620 channel map](https://github.com/NVIDIA/open-gpu-kernel-modules/blob/a4b95f6a2db0bba10ccaccef79190a3c18dcf14a/src/common/sdk/nvidia/inc/class/clc96f.h#L29) · [R620 channel registers](https://github.com/NVIDIA/open-gpu-kernel-modules/blob/a4b95f6a2db0bba10ccaccef79190a3c18dcf14a/src/common/inc/swref/published/blackwell/gb100/dev_ram.h#L30)
