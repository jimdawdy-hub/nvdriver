# RTX 5060 Ti peer access on PR #186 with 256 MiB and 16 GiB BAR1 windows

Original campaign through 2026-12-03 10:09 CST. The Nanbeige follow-up finished at 19:43 CST. [Original results spreadsheet](benchmark-results.xlsx) · [Original report](github-report.md) · [Runbook](VM104-RUNBOOK.md) · [Driver code review handoff](claude-driver-review-update.md) · [Original evidence archive](github-evidence.zip) · [Nanbeige results](compat/nanbeige-tp-20261203/RESULTS.md)

The physical campaign finished on December 3, 2026. We filed the upstream bring-up report while the final stock controls were running. This report includes those controls and the additional IQ3 repetitions. [QuixiAI/nvdriver #430](https://github.com/QuixiAI/nvdriver/issues/430)

Two 16 GiB GB206 cards passed verified cross-GPU reads, writes and copies on a local build of #186. Expanding BAR1 to 16 GiB on each card fixed a previously rejected 2 MiB peer mapping and let the standard NCCL-enabled Qwen2.5 1.5B llama-bench finish.

## Nanbeige4.3-33B tensor-parallel follow-up

On December 3, we ran Nanbeige4.3-33B Q5_K_M on both 5060 Tis with the same 16 GiB windows. With the driver held fixed, switching NCCL from system RAM to the direct GPU link raised 4,096-token prompt processing from 989.41 to 1,107.57 tokens/s (+11.94%). A 16,384-token prompt finished 1.75 seconds sooner. Generating 128 tokens improved from 29.71 to 30.14 tokens/s (+1.44%). Each median uses five samples. All four route checks returned the same answer and confirmed the selected transport from the model process. This supplement includes the stock and driver-disabled controls, layer-split results and all 125 timed samples. [Nanbeige benchmark and evidence](compat/nanbeige-tp-20261203/RESULTS.md)

## Historical model completion

| Driver and BAR1 per card | Direct GPU access | Qwen cases passed | DeepSeek cases passed |
| --- | --- | ---: | ---: |
| Stock 615.71.09, 256 MiB | Off | 24/24 | 7/7 |
| Stock 615.71.09, 16 GiB | Off | 24/24 | 7/7 |
| Build 8, 256 MiB | Off | 17/24 | 6/7 |
| Build 8, 256 MiB | On | 0/24 | 0/7 |
| Build 8, 16 GiB | Off | 23/24 | 3/7 |
| Build 8, 16 GiB | On | 24/24 | 7/7 |
| Build 9 with #294, 16 GiB | On | 13/24 | 7/7 |
| Build 9 with #294, 16 GiB | Off | 13/24 | 2/7 |

Both GPUs take part with direct access on or off. “On” lets one GPU read or write the other card’s memory over PCIe. With it off, the application can still move data through system RAM. The setting describes what the driver allows. The model or NCCL chooses which route to use. A completed case ran the original workload to the recorded stopping condition. The fixed-prompt cases also retain output token hashes. [All benchmark tables](compat/gb206-benchmark-tables.md)

The final stock checks also covered both one-card and two-card runs, seven bandwidth sizes, three NCCL routing policies, VRAM fragmentation, the 615/620 clients and four additional stock IQ3 repetitions. [Final verification and source receipts](compat/restored-stock-bar16g/stock-closeout.json)

The frozen driver that produced the on/off results is published at commit `a7d6b73b`. The separate #294 build also passed four physical calculations and 256 KiB peer reads, writes and copies in both directions. It also passed 1 GiB transfers at 5.21 GB/s read and 5.23 GB/s write in both directions. [Transfer measurements](compat/gb206-boot9bar16g-on-physical.json) [Frozen driver source](https://github.com/jimdawdy-hub/nvdriver/tree/a7d6b73bef722254cfbb895e8247f586dece4552) · [#294 source](https://github.com/jimdawdy-hub/nvdriver/tree/20a68b03c04c1e235f597cb8e17551df052940b1)

For code review, the source index identifies all 23 driver branches and 27 comparison tags by commit. The #360 changes for 615/620 clients and the later #186 startup-message changes each have a separate comparison against the frozen driver. [Source index](compat/gb206-boot9-source-archive.json) · [#294 allocator changes](https://github.com/jimdawdy-hub/nvdriver/compare/a7d6b73bef722254cfbb895e8247f586dece4552...20a68b03c04c1e235f597cb8e17551df052940b1) · [#360 client changes](https://github.com/jimdawdy-hub/nvdriver/compare/a7d6b73bef722254cfbb895e8247f586dece4552...61f2fbaff2dc17498c21d8fd4e75ccbbdd25eb88) · [#186 startup changes](https://github.com/jimdawdy-hub/nvdriver/compare/a7d6b73bef722254cfbb895e8247f586dece4552...c2b08698f347873b4bd0c911445120d0402afd5b)

The two `10de:2d04` cards are passed through with VFIO to a single Q35/SeaBIOS guest on Proxmox VE 9.2. The guest has 52 vCPUs and 104,000 MiB RAM. NVIDIA reports a shared host bridge (`PHB`). The guest ran Linux `7.3.0-11-generic`, NVIDIA 615.71.09 userspace and signed GSP/FSP firmware 620.73.04. The patch takes PR commit `772fcf0a` to the tested build `a7d6b73b`. The two window sizes used the same module and the same peer-on parameters, `force_p2p=0x11` and `dyn_bar1_p2p=1`. [Hardware and software configuration](compat/restored-stock-bar16g/stock-system-configuration.json)

The Supermicro `SYS-6028U-TRT+` uses an `X10DRU-i+` motherboard (rev. `1.02B`). Both RTX 5060 Ti cards occupied ×16 connectors on the `AOC-2UR68-i2XT` riser.

| Chassis position | Riser label in host firmware | GPU address on Proxmox | Electrical slot width | Link under Qwen load |
| --- | --- | --- | --- | --- |
| 1 | `SLOT2` | `0000:05:00.0` | PCIe Gen3 ×16 | PCIe Gen3 ×8 |
| 2 | `SLOT1` | `0000:03:00.0` | PCIe Gen3 ×8 | PCIe Gen3 ×8 |

Supermicro’s chassis diagram and the host firmware number these two slots in opposite order. The host root-port capabilities confirm the electrical widths. Four readings during a stock-driver 64K Qwen run showed **8.0 GT/s per lane on eight lanes** at both GPUs and their root ports. [Host slot records](compat/bar16g/host-pcie-slots.json) · [Four under-load readings](compat/bar16g/stock-pcie-links.json) · [Supermicro chassis diagram and electrical widths](https://www.supermicro.com/manuals/superserver/2U/MNL-1641.pdf#page=81)

| Observation | 256 MiB per GPU | 16 GiB per GPU |
| --- | --- | --- |
| Stock NVIDIA peer capability | Unsupported both ways | Unsupported both ways |
| nvdriver peer capability and 256 KiB data verification | Passed both ways | Passed both ways |
| nvdriver 256 MiB transfer | Peer setup returned `NV_ERR_NOT_SUPPORTED` | Verified reads at 5.21 GB/s and writes at 5.23 GB/s in both directions |
| Standard Qwen2.5 1.5B llama-bench, both GPUs | Loaded 29 layers, then failed at `cuMemSetAccess` | Loaded 29 layers and completed three prompt and three generation samples |

With 16 GiB assigned to each card, the same two GPUs gave these results. Each timing cell lists GPU 0 → GPU 1 first and GPU 1 → GPU 0 second.

| Check | NVIDIA 615.71.09 | Local #186 build 8 with sharing on |
| --- | --- | --- |
| NVIDIA read/write status | NS in both directions | OK in both directions |
| CUDA direct access and 256 KiB data check | CUDA reported no peer access in either direction | Copy, kernel read and kernel write matched every word in both directions |
| 256 KiB handoff, host RAM | 96.85 / 99.03 µs | 99.37 / 98.35 µs |
| 256 KiB handoff, direct PCIe | Unavailable | 65.34 / 65.92 µs |

Each timing is the median of six batches of 200 handoffs. [Stock driver and card measurements](compat/restored-stock-bar16g/stock-physical.json) · [nvdriver with sharing enabled](compat/gb206-boot8bar16g-on-physical.json)

On the #294 peer-off boot, the stock driver stopped at probe because one physical card’s programmed PCI addresses read zero. With the guest shut down, a rescan of that GPU’s bus restored its windows. Both drivers then passed four CUDA calculations and the peer-off controls behaved as requested. The physical host stayed up. [PCI readbacks and native controls](compat/gb206-boot9bar16g-off-stock-startup.json)

On the CPU, upstream #383 reduced a 256-object driver lookup from 124.57 to 6.55 ns. Our build 9 measured 126.21 ns on the same test. Each value is a seven-run median. [PR test results and scope](compat/gb206-boot9-pr-upstream-cpu-controls.json) · [Reproducible CPU fixture](compat/gb206-boot9-pr383-resource-lookup.rs)

The #383 lookup also worked when ported onto our exact #294 source. At 256 objects the median fell from 125.38 to 6.85 ns. At 32 it fell from 18.44 to 6.33 ns. The port passed 1,072 software tests, including a forced index-allocation failure followed by successful lookup, free and reuse. In the two native #294 captures, 17 and 26 explicit resources were outstanding at the median successful control request, with peaks across the calls of 105 and 96. [Paired CPU samples and capture counts](compat/gb206-boot12-pr383-resource-lookup.json) · [Port against #294](https://github.com/jimdawdy-hub/nvdriver/compare/20a68b03c04c1e235f597cb8e17551df052940b1...97dba0d324900e2b6bd052fec62db83a50695124)

On the two 5060 Tis, adding #383 to #294 changed Qwen 27B generation from 18.265 to 18.275 tokens/s with default application settings. Prompt processing went from 1,523 to 1,539 tokens/s at 4,096 tokens and from 1,549 to 1,552 at 16,384. Each median covers five samples on one boot per driver. [Six matched llama-bench phases and native startup samples](compat/gb206-boot12bar16g-off-pr383-comparison.json)

PR #400 applied cleanly to the measured #294 source and passed 1,072 software tests. A mixed resource-control cache lookup fell from 36.20 to 21.58 ns over nine paired CPU runs. A lookup for a missing entry rose from 29.22 to 30.01 ns. All twelve reviewed PRs through #408 retained the same function that requests a 4 KiB GPU page-table allocation. Two still change relevant work. PR #387 indexes existing table children, and #394 changes how the driver pins an application’s host pages. Their effect on the low-address memory pool remains unmeasured. [Twelve PR comparisons, software tests and CPU timings](compat/gb206-boot9-upstream-pr387-408.json) · [Tested #400 source](https://github.com/jimdawdy-hub/nvdriver/compare/20a68b03c04c1e235f597cb8e17551df052940b1...af17c01c721dc50b1d3ee5c90d23c85fb16d1c7f)

The stock 615.71.09 kernel ran all four native calculations with the pinned 620.73.04 CUDA library. Each verified 64 words and destroyed its context. That library reported CUDA API 13.5 (13050). The 615 CUDA library passed the same four checks and reported 13.4 (13040). On frozen build 8 and on #360, the identical 620 CUDA library stopped in `cuInit` with error 803 on all four attempts. The separate 620 NVML client returned error 18 on stock and succeeded on #360. All three kernel drivers faced the same client binaries, devices and CUDA test seeds. The stock test opened the clients separately. [Matching binary digests, calls and results](compat/restored-stock-bar16g/stock-pr360-comparison.json) · [Stock process outputs and kernel version-mismatch count](compat/restored-stock-bar16g/stock-pr360-clients.json)

PR #360 let NVIDIA’s 615.71.09 and 620.73.04 monitoring libraries open both GPUs at the same time. Each process reported its own version, in either opening order. On frozen build 8 the 620 monitoring library had returned error 18. With #360 the 615 CUDA library still passed four calculations, two on each card. All four attempts with the 620 CUDA library returned 803 during initialization. Both monitoring clients printed `[N/A]` for the cards’ PCI bus IDs on #360. NVIDIA’s installed 615 client printed both PCI addresses on stock. [#360 results on both cards](compat/gb206-boot10bar16g-off-pr360-clients.json) · [Frozen build 8 comparison](compat/gb206-boot8bar16g-off-pr360-clients.json)

The original instrumented run on build 7 identified a 2 MiB allocation at framebuffer offset 685,768,704 on the first GPU. The owner mapped it successfully and the second GPU returned `0x56`. With the larger windows on build 8, both GPUs returned success for that same owner, offset and length. The unchanged build 8 also reproduced the small-window benchmark failure. With the guest shut down, Linux on the physical host assigned both 16 GiB resources. The guest then read back 17,179,869,184 bytes per GPU. nvdriver mapped 17,102,209,024 bytes of each card’s firmware-reported framebuffer.

All seven full-window NVIDIA stock DeepSeek cases finished. The standalone native prefill rates were 330.05 and 396.11 input tokens/s on 15,435 and 61,665 tokens. The 6,461-token structured generation measured 44.37 tokens/s on stock, 39.01 on frozen build 8 with sharing on and 39.76 on #294 with sharing on. Each was measured once. All four fixed-prompt output digests differed between the two NVIDIA stock window sizes. [Matched DeepSeek inputs, rates and output checks](compat/restored-stock-bar16g/stock-deepseek-comparison.json) · [Stock local-cache counters](compat/restored-stock-bar16g/stock-deepseek-cache-routing.json)

With #294, DeepSeek passed 7/7 cases with sharing on and 2/7 off. Off, a repeated 64K prompt generated 256 tokens and the three-part native generation test completed. Both standalone prefill tests failed. The native structured workload reached 43.42 tokens/s off versus 39.76 on, once per setting. [Four fixed prompts on both builds and settings](compat/gb206-boot9bar16g-off-deepseek-fixed-comparison.json) · [Native processing and cache counters](compat/gb206-boot9bar16g-deepseek-native-comparison.json)

NVIDIA 615.71.09 completed all 24 Qwen runs with a 16 GiB window on each card. Each of the 24 generated outputs matched its 256 MiB NVIDIA control token for token. Every run locked the full host cache, and the kernel recorded zero failed 4 KiB DMA32 page allocations attributed to the model processes during those attempts. [Matched commands, rates and output checks](compat/restored-stock-bar16g/stock-qwen-comparison.json) · [Cache registration by attempt](compat/restored-stock-bar16g/stock-qwen-cache.json) · [Kernel warning counts](compat/restored-stock-bar16g/stock-qwen-dma32.json)

On the 64K IQ3 stock prompt, the two generations measured 96.40 and 75.04 tokens/s with identical output and full cache registration. A remote desktop session reconnected during the slower generation. The two later matched repeats generated the same tokens at 96.24 and 95.59 with no recorded desktop activity. [Repetition results](compat/restored-stock-bar16g/stock-qwen-iq3-repeat.json) · [Desktop activity by generation interval](compat/restored-stock-bar16g/stock-qwen-iq3-desktop.json)

Twelve Qwen cases passed with #294 in both settings. All twelve produced identical 256-token outputs. All 13 peer-off successes matched frozen build 8. With matched placement, IQ3 prefill averaged 1,687 input tokens/s off and 1,680 on at 16K, and 2,617 off and 2,604 on at 64K. Each average covers two runs. [Full Qwen comparison](compat/gb206-boot9bar16g-qwen-sharing.json)

On #294, sharing changed the 27B llama-bench long-prompt medians by less than 0.3%. At 4,096 input tokens the two GPUs processed 1,523 tokens/s off and 1,520 on. At 16,384 they processed 1,549 off and 1,554 on. Each median covers five samples. NCCL selected direct PCIe transfers only when sharing was enabled and NCCL was explicitly allowed to cross the host bridge. Its 256 MiB out-of-place all-reduce then reached 5.13 GB/s, compared with 3.48 GB/s using automatic placement on the same boot. [Matched long-prompt, NCCL and single-GPU measurements](compat/gb206-boot9bar16g-sharing-supplements.json)

In the first #294 peer-off 16K tests, the two layer-split attempts had the same host-cache placement and 256-token output as their peer-on counterparts. They averaged 1,458 input tokens/s off and 1,452 on. Generation averaged 50.96 tokens/s off and 52.15 on. [Four matched attempts and their cache state](compat/gb206-boot9bar16g-off-first-qwen.json)

A 64K layer-split repeat succeeded at 2,616.37 input and 46.27 generated tokens/s after the same command failed to obtain its handoff buffers. Both processes pinned zero of 60.41 GiB of model cache and logged one failed driver mapping-table allocation. All 256 tokens of the successful repeat matched build 8. [Matched 64K repeat](compat/gb206-boot9bar16g-off-64k-repeat.json)

Both #294 settings completed the 65,536-token Qwen layer-split replay with the prompt chunk capped at 8,192. Sharing off processed the prompt at 1,669.32 tokens/s and generated at 57.66 tokens/s. Sharing on measured 1,665.40 and 57.12. All 256 output tokens matched frozen build 8. Both capped processes pinned their entire 49.47 GiB host cache. The original uncapped commands failed in both settings. [Original and capped runs with cache placement](compat/gb206-boot9bar16g-qwen-split-cap-sharing.json)

**PR #294 fixed the fragmented allocation in its hardware test.** Each 5060 Ti started with 15,328 MiB free. The probe created gaps of 3,218 MiB, then requested a single 5,630 MiB allocation. Build 8 returned CUDA 801 on both cards. With #294, both cards passed the copy checks at selected offsets, matrix multiplication under both CUDA allocation APIs, neighboring-allocation integrity and memory reclamation. Each card passed all ten checks. [Frozen build on both cards](compat/gb206-boot8bar16g-on-pr294-scatter.json) · [PR #294 on both cards](compat/gb206-boot9bar16g-on-pr294-scatter.json)

In DeepSeek’s separate prefill tests with direct access on, build 9 processed 15,435 tokens at 301.42 tokens/s and 61,665 at 384.12. Frozen build 8 processed the same inputs at 329.14 and 390.85. Each prefill setting had one timed run per driver. [DeepSeek results](compat/gb206-boot9bar16g-on-deepseek.json) · [61 matched model phases](compat/gb206-boot9-pr294-model-comparison.tsv)

With direct access on, all 13 completed Qwen runs on #294 matched the frozen driver’s 256 tokens. Eleven attempts pinned the full model cache in system RAM, and all eleven succeeded. Of the thirteen attempts that pinned zero bytes, two succeeded. All thirteen logged driver mapping-table allocation failures. In the four original 64K cases, the layer-split error traced to a 1,280 MiB pinned system buffer and the peer-mode error traced to an approximately 88 MiB GPU allocation. [24 matched cases](compat/gb206-boot9bar16g-on-qwen-comparison.json) · [64K allocation paths](compat/gb206-boot9bar16g-on-64k-qwen.json)

The #294 peer-on 64K Qwen layer split completed when prompt chunks were capped at 8,192 tokens. The original 32,768-token chunk failed while allocating a 1,280 MiB pinned host buffer. The capped configuration needs 320 MiB per buffer and generated 256 tokens at 57.12 tokens/s after processing the prompt at 1,665.40 tokens/s. Its output matched the successful uncapped build 8 run token for token. The capped replay also pinned all 49.47 GiB of its RAM cache. The original pinned 0.00 of 60.41 GiB. Both the chunk size and cache state differed. [Capped replay](compat/gb206-boot9bar16g-on-qwen-split-cap.json) · [Original allocation failures](compat/gb206-boot9bar16g-on-64k-qwen.json)

With direct access on, #294 completed both 16K and both 64K DeepSeek prompts. Each produced 256 tokens. Generation measured 11.65 and 11.42 tokens/s at 16K, and 12.14 and 12.12 at 64K. All four still served 0% of expert lookups from the local GPU cache. The 4.81 GiB cache allocation reported out of memory on #294, compared with operation not supported on build 8. The generated text differed in every matched pair. [Four matched DeepSeek prompts](compat/gb206-boot9bar16g-on-deepseek-fixed-comparison.json)

With direct access on, the short native DeepSeek conversation recovered some local-cache hits on #294. The local GPU cache served 47,660 of 119,542 eligible lookups (39.9%). The engine failed to reopen its 4.81 GiB cache before the structured workload, and both remaining workloads recorded zero local hits. Across all three it served 3.1% of 1,530,340 routed lookups locally, compared with 0% on frozen build 8 and 32.4% on small-window stock. The 6,461-token structured workload ran at 39.76 tokens/s versus 39.01 on build 8. Each driver ran this three-part benchmark once. [DeepSeek native cache counters by fixture](compat/gb206-benchmark-tables.md) · [Frozen and stock routing](compat/gb206-boot8bar16g-deepseek-cache-routing.json)

Linux had also raised its usual free-memory threshold during 19 of the 24 driver mapping-table warnings. In 18 cases the available low-address RAM lay between the ordinary minimum and the raised minimum. A separate replay on frozen build 8 showed the same behavior. This narrows the memory conditions under which the failures occurred. [Kernel counters at each warning](compat/gb206-boot9bar16g-qwen-dma32-watermarks.json)

On NVIDIA stock with 16 GiB BAR1 on each GPU, NCCL used shared system memory (`SHM/direct`) with automatic routing, peer transport disabled, and the host bridge explicitly allowed. The 256 MiB out-of-place rates were 3.60, 3.62 and 3.55 GB/s respectively. All three policies passed their data checks. On frozen build 8 with driver sharing enabled, explicitly allowing the bridge with `NCCL_P2P_LEVEL=PHB` selected GPU-to-GPU transport and reached 5.13 GB/s, up from 3.52 with automatic routing. [Stock automatic and disabled](compat/restored-stock-bar16g/diagnostics/nccl/nccl-results.json) · [Stock PHB](compat/restored-stock-bar16g/diagnostics/nccl-phb/nccl-results.json) · [All NCCL samples](compat/gb206-benchmark-tables.md)

Full-window NVIDIA stock processed the 4,096- and 16,384-token prompts at 1,524.61 and 1,553.27 input tokens/s. The corresponding #294 medians were 1,523.20 and 1,549.44 with sharing off and 1,520.50 and 1,554.01 with sharing on. All configurations used the same 27B model and five samples per phase. [Checked stock and nvdriver llama-bench comparison](compat/restored-stock-bar16g/stock-llama-27b-comparison.json)

On the 27B llama-bench, #294 generated 18.26 tokens/s with direct access off and 18.25 with it on. The 512-token prompt medians were 938.29 and 952.06 tokens/s, respectively. Each median covers five samples. Compiling out NCCL gave 18.26 generated tokens/s in both settings. Across build 8 and #294, all eight draft-disabled chats produced the same 150-token reply. All four draft-enabled chats failed on the same 614,465,536-byte allocation on the second GPU. [Matched llama-bench and chat measurements](compat/gb206-boot9bar16g-off-llama.json)

On the small window, one DeepSeek routing-weight allocation reported "out of device memory". The actual 7.5 MiB CUDA request returned 801, `cudaErrorNotSupported`. On the full window, direct GPU reads and writes verified up to 1 GiB per transfer. Qwen IQ3 averaged 89.02 and 92.19 generated tokens/s at 16K and 64K with direct access on, and 90.23 and 92.48 with it off. All 23 common Qwen outputs matched. On the 65,536-token IQ3 prompt, prefill averaged 25.15 s with P2P on and 25.29 s off. The 27B llama-bench default measured 18.23 tokens/s on and 18.26 off. Explicitly allowing the host bridge in NCCL changed 256 MiB all-reduce from 3.52 to 5.13 GB/s. [Benchmark tables](compat/gb206-benchmark-tables.md)

The full-window peer-on DeepSeek 16K prompts generated 256 tokens at 13.13 and 12.24 tokens/s. The 64K pair measured 12.85 and 12.18. With P2P off, all four stopped during prompt processing. All three native benchmarks still ran with P2P off, despite the driver's refusal to reopen a 4.81 GiB local GPU expert cache. On both unpatched GPUs, upstream #294's fragmentation test failed a 5,630 MiB request with CUDA 801. Its allocator passed the matched CPU-side fragmented allocation. [Matched fixed prompts](compat/gb206-boot8bar16g-off-deepseek-first.json) · [Native and fixed DeepSeek results](compat/gb206-boot8bar16g-off-deepseek.json)

During the three native DeepSeek generation workloads, the stock driver served 32.4% of all expert lookups from the first GPU’s cache. Build 8 served 0% there in all three configurations that completed the workloads. The same-window comparison isolates this difference even with sharing off and 256 MiB per card. On full windows the second GPU served 67.3% with sharing on and 67.5% with sharing off. These are the engine’s routing counters. [DeepSeek routing counters and native benchmark records](compat/gb206-boot8bar16g-deepseek-cache-routing.json)

On the slow peer-on Qwen 16K run, nvdriver failed to allocate a 4 KiB DMA32 page for its mapping table. Qwen locked zero bytes of its 60.08 GiB RAM cache and generated 35.63 tokens/s. Its repeat locked the full cache and returned the same tokens at 64.57. A separate reproduction traced 99.92% of the anonymous low-address pages at pressure to Qwen's model cache. [Memory evidence](compat/gb206-boot8bar16g-dma32-attribution.json)

All 17 completed Qwen outputs on small-window peer-off differed from fresh stock. Each run had 268–380 fewer GPU-resident expert slots. In a controlled two-card IQ3 16K run on stock, matching nvdriver’s 4,714 and 7,532 expert slots reproduced all 256 nvdriver tokens exactly. The other 16 cases used automatic placement. The 27B draft-disabled llama.cpp chat produced the same 150-token text on stock and both successful nvdriver configurations.

The accompanying evidence archive contains the cumulative patch (`compat/gb206-port.patch`), the measured map comparison (`compat/bar16g/scratch-before-after.json`), individual transfer results, token hashes and the workload replay instructions. The runbook is `VM104-RUNBOOK.md` and the detailed experimental record is `github-report.md`.
