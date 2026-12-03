# VM104 benchmark tables

Snapshot taken 2026-12-03 10:09:42 CST. Both cards are 16 GiB RTX 5060 Ti GPUs. The window sizes below refer to BAR1. Stock is NVIDIA 615.71.09. Build 7 advertised peer access with its two switches off. Build 8 made off disable peer access. On/off in the column headings means **direct GPU access (P2P)**. When enabled, each GPU can read or write the other card’s memory over PCIe. Both cards can run a model with P2P off, using host RAM for transfers. The window is the portion of each card’s memory its neighbor can address. A pending cell had no completed attempt at the snapshot. A failed cell has no token rate. Native DeepSeek workloads retain timing and token counts. The fixed-prompt runs also retain an output hash.

## Model totals

| Configuration | Family | Planned | Attempted | Successful | Failed | Pending |
| --- | --- | --- | --- | --- | --- | --- |
| Nov stock | qwen | 24 | 24 | 24 | 0 | 0 |
| Nov stock | deepseek | 7 | 7 | 7 | 0 | 0 |
| Stock 256M | qwen | 24 | 24 | 24 | 0 | 0 |
| Stock 256M | deepseek | 7 | 7 | 7 | 0 | 0 |
| B7 256M | qwen | 24 | 24 | 0 | 24 | 0 |
| B7 256M | deepseek | 7 | 7 | 0 | 7 | 0 |
| B8 256M off | qwen | 24 | 24 | 17 | 7 | 0 |
| B8 256M off | deepseek | 7 | 7 | 6 | 1 | 0 |
| B8 256M on | qwen | 24 | 24 | 0 | 24 | 0 |
| B8 256M on | deepseek | 7 | 7 | 0 | 7 | 0 |
| B8 16G on | qwen | 24 | 24 | 24 | 0 | 0 |
| B8 16G on | deepseek | 7 | 7 | 7 | 0 | 0 |
| B8 16G off | qwen | 24 | 24 | 23 | 1 | 0 |
| B8 16G off | deepseek | 7 | 7 | 3 | 4 | 0 |
| PR294 16G on | qwen | 24 | 24 | 13 | 11 | 0 |
| PR294 16G on | deepseek | 7 | 7 | 7 | 0 | 0 |
| PR294 16G off | qwen | 24 | 24 | 13 | 11 | 0 |
| PR294 16G off | deepseek | 7 | 7 | 2 | 5 | 0 |
| Stock 16G | qwen | 24 | 24 | 24 | 0 | 0 |
| Stock 16G | deepseek | 7 | 7 | 7 | 0 | 0 |

## Model phases

Each driver column is tokens per second. Prefill measures reading the prompt. Decode measures generating the answer. Each historical repetition has its own row. M and G in column labels mean MiB and GiB.

| Historical case | Phase | Archive tokens | Nov stock | Stock 256M | B7 256M | B8 256M off | B8 256M on | B8 16G on | B8 16G off | PR294 16G on | PR294 16G off | Stock 16G |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| qwen-control-16384-1-peer | prefill | 16384 | 1,436.70 | 1,443.40 | Failed | 1,284.49 | Failed | 1,343.81 | 1,299.81 | 1,307.39 | 1,416.47 | 1,439.23 |
| qwen-control-16384-1-peer | decode | 256 | 67.53 | 70.13 | Failed | 34.39 | Failed | 35.63 | 33.16 | 35.03 | 65.08 | 68.03 |
| qwen-control-16384-2-split | prefill | 16384 | 1,466.29 | 1,487.60 | Failed | 1,460.59 | Failed | 1,455.71 | 1,452.34 | 1,441.85 | 1,456.16 | 1,495.07 |
| qwen-control-16384-2-split | decode | 256 | 57.15 | 53.58 | Failed | 52.59 | Failed | 50.92 | 53.07 | 52.39 | 50.45 | 52.89 |
| qwen-control-16384-3-split | prefill | 16384 | 1,483.90 | 1,488.09 | Failed | 1,451.79 | Failed | 1,446.29 | 1,456.98 | 1,462.99 | 1,459.96 | 1,489.96 |
| qwen-control-16384-3-split | decode | 256 | 55.06 | 52.20 | Failed | 51.37 | Failed | 53.56 | 53.30 | 51.91 | 51.47 | 54.16 |
| qwen-control-16384-4-peer | prefill | 16384 | 1,441.86 | 1,452.38 | Failed | 1,368.16 | Failed | 1,440.55 | 1,428.45 | Failed | Failed | 1,452.19 |
| qwen-control-16384-4-peer | decode | 256 | 71.38 | 69.02 | Failed | 37.25 | Failed | 64.57 | 64.51 | Failed | Failed | 67.07 |
| qwen-control-65536-1-peer | prefill | 65536 | 2,554.87 | 2,613.46 | Failed | 1,758.42 | Failed | 2,564.57 | Failed | Failed | Failed | 2,612.27 |
| qwen-control-65536-1-peer | decode | 256 | 71.96 | 64.69 | Failed | 42.74 | Failed | 64.19 | Failed | Failed | Failed | 66.19 |
| qwen-control-65536-2-split | prefill | 65536 | 2,832.92 | 2,856.50 | Failed | Failed | Failed | 2,818.47 | 2,821.46 | Failed | Failed | 2,866.34 |
| qwen-control-65536-2-split | decode | 256 | 59.74 | 56.56 | Failed | Failed | Failed | 58.93 | 58.89 | Failed | Failed | 57.03 |
| qwen-control-65536-3-split | prefill | 65536 | 2,803.25 | 2,862.83 | Failed | Failed | Failed | 2,822.35 | 2,812.10 | Failed | Failed | 2,835.63 |
| qwen-control-65536-3-split | decode | 256 | 23.62 | 55.28 | Failed | Failed | Failed | 58.15 | 26.78 | Failed | Failed | 56.16 |
| qwen-control-65536-4-peer | prefill | 65536 | 2,446.60 | 2,604.91 | Failed | Failed | Failed | 2,563.00 | 2,537.80 | Failed | Failed | 2,606.10 |
| qwen-control-65536-4-peer | decode | 256 | 30.92 | 69.80 | Failed | Failed | Failed | 64.27 | 64.64 | Failed | Failed | 68.55 |
| qwen-followup-followup-16384-1-peer-exclusive | prefill | 16384 | 1,431.65 | 1,452.84 | Failed | 1,406.38 | Failed | 1,436.15 | 1,408.17 | 1,410.10 | 1,416.35 | 1,446.53 |
| qwen-followup-followup-16384-1-peer-exclusive | decode | 256 | 59.02 | 56.69 | Failed | 62.04 | Failed | 64.52 | 65.72 | 63.83 | 58.24 | 56.94 |
| qwen-followup-followup-16384-2-prefill8192 | prefill | 16384 | 1,019.10 | 1,036.17 | Failed | 926.43 | Failed | 1,015.09 | 995.27 | Failed | Failed | 1,036.69 |
| qwen-followup-followup-16384-2-prefill8192 | decode | 256 | 65.34 | 63.97 | Failed | 33.40 | Failed | 63.33 | 61.62 | Failed | Failed | 64.09 |
| qwen-followup-followup-16384-3-prefill8192 | prefill | 16384 | 1,022.54 | 1,031.58 | Failed | 930.14 | Failed | 1,009.29 | 998.70 | Failed | Failed | 1,035.89 |
| qwen-followup-followup-16384-3-prefill8192 | decode | 256 | 64.35 | 62.33 | Failed | 32.21 | Failed | 66.26 | 65.77 | Failed | Failed | 64.43 |
| qwen-followup-followup-16384-4-peer-exclusive | prefill | 16384 | 1,425.32 | 1,460.73 | Failed | 1,437.26 | Failed | 1,420.48 | 1,397.59 | 1,413.14 | 1,423.62 | 1,454.79 |
| qwen-followup-followup-16384-4-peer-exclusive | decode | 256 | 60.76 | 58.00 | Failed | 61.30 | Failed | 63.76 | 64.11 | 60.22 | 60.55 | 59.76 |
| qwen-followup-followup-65536-1-peer | prefill | 65536 | 2,583.97 | 2,615.11 | Failed | Failed | Failed | 2,548.75 | 2,524.97 | Failed | Failed | 2,605.59 |
| qwen-followup-followup-65536-1-peer | decode | 256 | 71.28 | 67.04 | Failed | Failed | Failed | 65.23 | 60.51 | Failed | Failed | 68.33 |
| qwen-followup-followup-65536-2-split | prefill | 65536 | 2,795.81 | 2,837.45 | Failed | 2,570.74 | Failed | 2,829.08 | 2,797.71 | Failed | Failed | 2,853.09 |
| qwen-followup-followup-65536-2-split | decode | 256 | 56.17 | 57.32 | Failed | 46.17 | Failed | 58.46 | 55.97 | Failed | Failed | 57.24 |
| qwen-followup-followup-65536-3-split | prefill | 65536 | 2,836.06 | 2,870.07 | Failed | Failed | Failed | 2,827.09 | 2,794.04 | Failed | 2,616.37 | 2,852.50 |
| qwen-followup-followup-65536-3-split | decode | 256 | 60.42 | 56.05 | Failed | Failed | Failed | 58.16 | 56.76 | Failed | 46.27 | 56.14 |
| qwen-followup-followup-65536-4-peer | prefill | 65536 | 2,569.36 | 2,618.79 | Failed | 2,378.70 | Failed | 2,552.68 | 2,522.46 | Failed | Failed | 2,597.71 |
| qwen-followup-followup-65536-4-peer | decode | 256 | 70.35 | 68.18 | Failed | 37.95 | Failed | 66.70 | 63.66 | Failed | Failed | 68.97 |
| qwen-followup-followup-65536-5-peer-exclusive | prefill | 65536 | 1,840.67 | 1,867.86 | Failed | 1,830.97 | Failed | 1,834.22 | 1,809.93 | 1,822.34 | 1,849.66 | 1,867.98 |
| qwen-followup-followup-65536-5-peer-exclusive | decode | 256 | 67.03 | 62.84 | Failed | 59.92 | Failed | 62.14 | 57.05 | 58.94 | 58.31 | 55.14 |
| qwen-followup-followup-65536-6-prefill8192 | prefill | 65536 | 823.90 | 837.05 | Failed | Failed | Failed | 822.03 | 818.68 | 801.40 | Failed | 841.66 |
| qwen-followup-followup-65536-6-prefill8192 | decode | 256 | 64.98 | 59.88 | Failed | Failed | Failed | 61.68 | 58.63 | 35.55 | Failed | 65.67 |
| qwen-followup-followup-65536-7-prefill8192 | prefill | 65536 | 822.72 | 835.65 | Failed | Failed | Failed | 827.66 | 811.68 | 819.31 | 793.37 | 841.83 |
| qwen-followup-followup-65536-7-prefill8192 | decode | 256 | 65.53 | 66.31 | Failed | Failed | Failed | 61.44 | 60.48 | 61.74 | 33.70 | 64.04 |
| qwen-followup-followup-65536-8-peer-exclusive | prefill | 65536 | 1,839.81 | 1,868.03 | Failed | 1,847.57 | Failed | 1,830.73 | 1,809.38 | 1,832.32 | 1,837.77 | 1,863.24 |
| qwen-followup-followup-65536-8-peer-exclusive | decode | 256 | 65.95 | 60.68 | Failed | 59.46 | Failed | 60.88 | 60.22 | 59.29 | 59.67 | 62.00 |
| qwen-iq3-iq3-16384-1 | prefill | 16384 | 1,694.10 | 1,710.28 | Failed | 1,669.55 | Failed | 1,672.78 | 1,668.70 | 1,679.15 | 1,684.49 | 1,712.66 |
| qwen-iq3-iq3-16384-1 | decode | 256 | 108.14 | 97.23 | Failed | 87.38 | Failed | 89.11 | 89.24 | 88.13 | 89.76 | 95.32 |
| qwen-iq3-iq3-16384-2 | prefill | 16384 | 1,678.96 | 1,700.47 | Failed | 1,681.36 | Failed | 1,680.46 | 1,676.52 | 1,680.74 | 1,689.61 | 1,712.91 |
| qwen-iq3-iq3-16384-2 | decode | 256 | 105.15 | 102.70 | Failed | 86.80 | Failed | 88.94 | 91.23 | 86.25 | 86.80 | 101.91 |
| qwen-iq3-iq3-65536-1 | prefill | 65536 | 2,620.50 | 2,645.90 | Failed | 2,603.63 | Failed | 2,603.67 | 2,598.06 | 2,603.41 | 2,615.59 | 2,655.85 |
| qwen-iq3-iq3-65536-1 | decode | 256 | 100.38 | 94.03 | Failed | 91.31 | Failed | 91.72 | 92.49 | 91.27 | 92.73 | 96.40 |
| qwen-iq3-iq3-65536-2 | prefill | 65536 | 2,632.34 | 2,650.59 | Failed | 2,620.01 | Failed | 2,608.28 | 2,584.41 | 2,603.89 | 2,619.06 | 2,603.02 |
| qwen-iq3-iq3-65536-2 | decode | 256 | 100.37 | 96.35 | Failed | 90.69 | Failed | 92.67 | 92.47 | 89.72 | 92.31 | 75.04 |
| deepseek-matched-16384-1-peer | prefill | 16384 | 496.09 | 325.05 | Failed | Failed | Failed | 303.72 | Failed | 288.50 | Failed | 340.65 |
| deepseek-matched-16384-1-peer | decode | 256 | 17.00 | 12.47 | Failed | Failed | Failed | 13.13 | Failed | 11.65 | Failed | 13.70 |
| deepseek-matched-16384-2-peer | prefill | 16384 | 504.85 | 342.94 | Failed | 317.91 | Failed | 243.67 | Failed | 276.67 | Failed | 351.62 |
| deepseek-matched-16384-2-peer | decode | 256 | 16.64 | 11.70 | Failed | 12.02 | Failed | 12.24 | Failed | 11.42 | Failed | 12.66 |
| deepseek-matched-65536-1-peer | prefill | 65536 | 567.55 | 410.59 | Failed | 383.07 | Failed | 388.76 | Failed | 374.93 | Failed | 397.14 |
| deepseek-matched-65536-1-peer | decode | 256 | 16.23 | 11.55 | Failed | 10.93 | Failed | 12.85 | Failed | 12.14 | Failed | 12.08 |
| deepseek-matched-65536-2-peer | prefill | 65536 | 564.49 | 411.47 | Failed | 383.25 | Failed | 379.31 | Failed | 377.30 | 370.76 | 392.40 |
| deepseek-matched-65536-2-peer | decode | 256 | 16.51 | 11.32 | Failed | 11.11 | Failed | 12.18 | Failed | 12.12 | 12.78 | 11.73 |
| deepseek-decode | tg conv | 853 | 19.31 | 15.28 | Failed | 15.86 | Failed | 16.23 | 14.56 | 15.21 | 16.79 | 16.05 |
| deepseek-decode | tg struct | 6461 | 31.09 | 42.94 | Failed | 41.60 | Failed | 39.01 | 38.65 | 39.76 | 43.42 | 44.37 |
| deepseek-decode | tg prose | 1174 | 22.67 | 17.85 | Failed | 17.55 | Failed | 15.89 | 16.14 | 17.18 | 17.84 | 17.13 |
| deepseek-prefill-16k | pp16384 | 15435 | 505.99 | 337.59 | Failed | 324.33 | Failed | 329.14 | 312.44 | 301.42 | Failed | 330.05 |
| deepseek-prefill-64k | pp65536 | 61665 | 581.25 | 450.48 | Failed | 386.92 | Failed | 390.85 | 392.52 | 384.12 | Failed | 396.11 |

## DeepSeek cache hits

Each row covers one generation fixture. The engine excludes experts served by bus copy or the second GPU from counted lookups.

| Configuration | Decode fixture | Generated tokens | Local cache hits | Counted lookups | Local hit rate (%) |
| --- | --- | --- | --- | --- | --- |
| Nov stock | tg conv | 853 | 51437 | 81238 | 63.32 |
| Nov stock | tg struct | 6461 | 231665 | 391860 | 59.12 |
| Nov stock | tg prose | 1174 | 69311 | 102430 | 67.67 |
| Stock 256M | tg conv | 785 | 51942 | 124471 | 41.73 |
| Stock 256M | tg struct | 6461 | 368908 | 651995 | 56.58 |
| Stock 256M | tg prose | 1136 | 68868 | 153826 | 44.77 |
| B8 256M off | tg conv | 777 | 0 | 79704 | 0 |
| B8 256M off | tg struct | 6461 | 0 | 314562 | 0 |
| B8 256M off | tg prose | 1136 | 0 | 95198 | 0 |
| B8 16G on | tg conv | 801 | 0 | 78275 | 0 |
| B8 16G on | tg struct | 6461 | 0 | 315935 | 0 |
| B8 16G on | tg prose | 1200 | 0 | 106292 | 0 |
| B8 16G off | tg conv | 785 | 0 | 79332 | 0 |
| B8 16G off | tg struct | 6461 | 0 | 318599 | 0 |
| B8 16G off | tg prose | 1004 | 0 | 82249 | 0 |
| PR294 16G on | tg conv | 738 | 47660 | 119542 | 39.87 |
| PR294 16G on | tg struct | 6461 | 0 | 317774 | 0 |
| PR294 16G on | tg prose | 1200 | 0 | 99789 | 0 |
| PR294 16G off | tg conv | 968 | 59840 | 150758 | 39.69 |
| PR294 16G off | tg struct | 6461 | 347565 | 626936 | 55.44 |
| PR294 16G off | tg prose | 1200 | 78209 | 166103 | 47.08 |
| Stock 16G | tg conv | 765 | 46922 | 119688 | 39.20 |
| Stock 16G | tg struct | 6461 | 362157 | 643158 | 56.31 |
| Stock 16G | tg prose | 1200 | 69262 | 166158 | 41.68 |

## Additional model runs

| Configuration | Run | Outcome | Prompt tokens | Prompt tok/s | Generated tokens | Generation tok/s | Wall s |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Stock 256M | llama-historical-chat | failed | — | — | — | — | — |
| Stock 256M | llama-historical-chat-no-draft | ran | 228 | 310.31 | 150 | 17.89 | 9.08 |
| Stock 256M | llama-historical-chat-no-draft-nccl-off | ran | 228 | 297.43 | 150 | 17.87 | 9.11 |
| Stock 256M | iq3-16k-02 | ran | 16384 | 1,711.27 | 256 | 50.76 | — |
| Stock 256M | iq3-matched-experts | ran | 16384 | — | 256 | 91.51 | — |
| Stock 256M | iq3-matched-experts | ran | 16384 | — | 256 | 77.84 | — |
| B7 256M | iq3-16k-02 | ran | 16384 | 1,667.70 | 256 | 49.43 | — |
| B8 256M off | llama-historical-chat | failed | — | — | — | — | — |
| B8 256M off | llama-historical-chat-no-draft | ran | 228 | 270.89 | 150 | 17.90 | 9.17 |
| B8 256M off | qwen-64k-split-8192 | ran | 65536 | 1,674.50 | 256 | 56.12 | — |
| B8 256M on | llama-historical-chat | failed | — | — | — | — | — |
| B8 256M on | llama-historical-chat-no-draft | failed | — | — | — | — | — |
| B8 256M on | llama-historical-chat-no-draft-nccl-off | ran | 228 | 299.38 | 150 | 17.85 | 9.11 |
| B8 16G on | llama-historical-chat | failed | — | — | — | — | — |
| B8 16G on | llama-historical-chat-no-draft | ran | 228 | 299.92 | 150 | 17.90 | 9.09 |
| B8 16G on | llama-historical-chat-no-draft-nccl-off | ran | 228 | 288.64 | 150 | 17.85 | 9.14 |
| B8 16G on | iq3-16k-02 | ran | 16384 | 1,662.81 | 256 | 46.08 | — |
| B8 16G on | qwen-cache-attribution qwen-control-16384-1-peer | ran | 16384 | 1,307.21 | 256 | 35.34 | 85.16 |
| B8 16G off | llama-historical-chat | failed | — | — | — | — | — |
| B8 16G off | llama-historical-chat-no-draft | ran | 228 | 293.42 | 150 | 17.85 | 9.13 |
| B8 16G off | llama-historical-chat-no-draft-nccl-off | ran | 228 | 280.16 | 150 | 17.87 | 9.16 |
| B8 16G off | iq3-16k-02 | ran | 16384 | 1,676.47 | 256 | 44.66 | — |
| PR294 16G on | llama-historical-chat | failed | — | — | — | — | — |
| PR294 16G on | llama-historical-chat-no-draft | ran | 228 | 296.80 | 150 | 17.90 | 9.10 |
| PR294 16G on | llama-historical-chat-no-draft-nccl-off | ran | 228 | 299.12 | 150 | 17.85 | 9.11 |
| PR294 16G on | iq3-16k-02 | ran | 16384 | 1,694.35 | 256 | 43.78 | — |
| PR294 16G on | qwen-64k-split-8192 | ran | 65536 | 1,665.40 | 256 | 57.12 | — |
| PR294 16G off | llama-historical-chat | failed | — | — | — | — | — |
| PR294 16G off | llama-historical-chat-no-draft | ran | 228 | 290.40 | 150 | 17.82 | 9.15 |
| PR294 16G off | llama-historical-chat-no-draft-nccl-off | ran | 228 | 293.11 | 150 | 17.90 | 9.11 |
| PR294 16G off | iq3-16k-02 | ran | 16384 | 1,673.89 | 256 | 45.27 | — |
| PR294 16G off | qwen-64k-split-8192 | ran | 65536 | 1,669.32 | 256 | 57.66 | — |
| Stock 16G | llama-historical-chat | failed | — | — | — | — | — |
| Stock 16G | llama-historical-chat-no-draft | ran | 228 | 294.17 | 150 | 17.83 | 9.14 |
| Stock 16G | llama-historical-chat-no-draft-nccl-off | ran | 228 | 317.18 | 150 | 17.90 | 9.05 |
| Stock 16G | iq3-16k-02 | ran | 16384 | 1,700.41 | 256 | 54.62 | — |
| Stock 16G | qwen-64k-split-8192 | ran | 65536 | 1,704.20 | 256 | 54.58 | — |
| Stock 16G | qwen-iq3-repeat qwen-iq3-iq3-16384-1 | ran | 16384 | 1,703.56 | 256 | 99.73 | 60.03 |
| Stock 16G | qwen-iq3-repeat qwen-iq3-iq3-16384-2 | ran | 16384 | 1,689.70 | 256 | 98.57 | 59.36 |
| Stock 16G | qwen-iq3-repeat qwen-iq3-iq3-65536-1 | ran | 65536 | 2,645.22 | 256 | 96.24 | 81.75 |
| Stock 16G | qwen-iq3-repeat qwen-iq3-iq3-65536-2 | ran | 65536 | 2,641.85 | 256 | 95.59 | 82.15 |

## llama-bench

| Configuration | Run | Model | Application P2P | Outcome | GPU layers | Phase | Tokens | Samples | Median tok/s | Failure or text check |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Stock 256M | llama-matrix | qwen | default | passed | 29 | prompt | 512 | 3 | 12,843.45 | — |
| Stock 256M | llama-matrix | qwen | default | passed | 29 | generation | 128 | 3 | 314.05 | — |
| Stock 256M | llama-matrix | qwen | requested | passed | 29 | prompt | 512 | 3 | 12,710.78 | — |
| Stock 256M | llama-matrix | qwen | requested | passed | 29 | generation | 128 | 3 | 315.15 | — |
| Stock 256M | llama-matrix | stories | default | passed | 7 | prompt | 128 | 15 | 111,608.41 | — |
| Stock 256M | llama-matrix | stories | default | passed | 7 | generation | 64 | 15 | 3,425.21 | — |
| Stock 256M | llama-matrix | stories | requested | passed | 7 | prompt | 128 | 15 | 104,922.42 | — |
| Stock 256M | llama-matrix | stories | requested | passed | 7 | generation | 64 | 15 | 3,446.53 | — |
| Stock 256M | llama-matrix | stories-text | default | passed | — | — | — | 0 | — | 31 decode evaluations |
| Stock 256M | llama-matrix | stories-text | requested | passed | — | — | — | 0 | — | 31 decode evaluations |
| Stock 256M | llama-nccl-off | qwen-nccl-off | default | passed | 29 | prompt | 512 | 3 | 12,642.16 | — |
| Stock 256M | llama-nccl-off | qwen-nccl-off | default | passed | 29 | generation | 128 | 3 | 315.14 | — |
| Stock 256M | llama-qwen-27b | qwen-27b | default | passed | 66 | prompt | 512 | 5 | 942.41 | — |
| Stock 256M | llama-qwen-27b | qwen-27b | default | passed | 66 | generation | 128 | 5 | 18.25 | — |
| Stock 256M | llama-qwen-27b | qwen-27b | requested | passed | 66 | prompt | 512 | 5 | 935.44 | — |
| Stock 256M | llama-qwen-27b | qwen-27b | requested | passed | 66 | generation | 128 | 5 | 18.25 | — |
| Stock 256M | llama-qwen-27b-nccl-off | qwen-27b-nccl-off | default | passed | 66 | prompt | 512 | 5 | 951.34 | — |
| Stock 256M | llama-qwen-27b-nccl-off | qwen-27b-nccl-off | default | passed | 66 | generation | 128 | 5 | 18.26 | — |
| B8 256M off | llama-matrix | qwen | default | passed | 29 | prompt | 512 | 3 | 12,557.38 | — |
| B8 256M off | llama-matrix | qwen | default | passed | 29 | generation | 128 | 3 | 314.77 | — |
| B8 256M off | llama-matrix | qwen | requested | passed | 29 | prompt | 512 | 3 | 12,164.45 | — |
| B8 256M off | llama-matrix | qwen | requested | passed | 29 | generation | 128 | 3 | 313.75 | — |
| B8 256M off | llama-matrix | stories | default | passed | 7 | prompt | 128 | 15 | 110,150.92 | — |
| B8 256M off | llama-matrix | stories | default | passed | 7 | generation | 64 | 15 | 3,401.99 | — |
| B8 256M off | llama-matrix | stories | requested | passed | 7 | prompt | 128 | 15 | 113,038.26 | — |
| B8 256M off | llama-matrix | stories | requested | passed | 7 | generation | 64 | 15 | 3,532.25 | — |
| B8 256M off | llama-matrix | stories-text | default | passed | — | — | — | 0 | — | 31 decode evaluations |
| B8 256M off | llama-matrix | stories-text | requested | passed | — | — | — | 0 | — | 31 decode evaluations |
| B8 256M off | llama-nccl-off | qwen-nccl-off | default | passed | 29 | prompt | 512 | 3 | 12,001.36 | — |
| B8 256M off | llama-nccl-off | qwen-nccl-off | default | passed | 29 | generation | 128 | 3 | 310.85 | — |
| B8 256M off | llama-qwen-27b | qwen-27b | default | passed | 66 | prompt | 512 | 5 | 938.97 | — |
| B8 256M off | llama-qwen-27b | qwen-27b | default | passed | 66 | generation | 128 | 5 | 18.26 | — |
| B8 256M off | llama-qwen-27b | qwen-27b | requested | passed | 66 | prompt | 512 | 5 | 954.52 | — |
| B8 256M off | llama-qwen-27b | qwen-27b | requested | passed | 66 | generation | 128 | 5 | 18.26 | — |
| B8 256M on | llama-matrix | qwen | default | failed (134) | 29 | — | — | 0 | — | cuMemSetAccess |
| B8 256M on | llama-matrix | qwen | requested | failed (1) | — | — | — | 0 | — | model buffer cudaMalloc |
| B8 256M on | llama-matrix | stories | default | passed | 7 | prompt | 128 | 15 | 101,203.93 | — |
| B8 256M on | llama-matrix | stories | default | passed | 7 | generation | 64 | 15 | 3,413.88 | — |
| B8 256M on | llama-matrix | stories | requested | failed (134) | 7 | — | — | 0 | — | cuBLAS workspace cudaMalloc |
| B8 256M on | llama-matrix | stories-text | default | passed | — | — | — | 0 | — | 31 decode evaluations |
| B8 256M on | llama-matrix | stories-text | requested | passed | — | — | — | 0 | — | 31 decode evaluations |
| B8 256M on | llama-nccl-off | qwen-nccl-off | default | passed | 29 | prompt | 512 | 3 | 11,802.15 | — |
| B8 256M on | llama-nccl-off | qwen-nccl-off | default | passed | 29 | generation | 128 | 3 | 312.84 | — |
| B8 256M on | llama-qwen-27b | qwen-27b | default | failed (134) | 66 | — | — | 0 | — | cuMemSetAccess |
| B8 256M on | llama-qwen-27b | qwen-27b | requested | failed (1) | — | — | — | 0 | — | model buffer cudaMalloc |
| B8 256M on | llama-qwen-27b-confirmation | qwen-27b | default | failed (134) | 66 | — | — | 0 | — | cuMemSetAccess |
| B8 256M on | llama-qwen-27b-confirmation | qwen-27b | requested | failed (1) | — | — | — | 0 | — | model buffer cudaMalloc |
| B8 256M on | llama-qwen-27b-nccl-off | qwen-27b-nccl-off | default | passed | 66 | prompt | 512 | 5 | 956.29 | — |
| B8 256M on | llama-qwen-27b-nccl-off | qwen-27b-nccl-off | default | passed | 66 | generation | 128 | 5 | 18.26 | — |
| B8 16G on | llama-27b-nccl-phb | qwen-27b | default | passed | 66 | prompt | 512 | 5 | 942.48 | — |
| B8 16G on | llama-27b-nccl-phb | qwen-27b | default | passed | 66 | generation | 128 | 5 | 18.26 | — |
| B8 16G on | llama-27b-nccl-phb | qwen-27b | requested | passed | 66 | prompt | 512 | 5 | 937.54 | — |
| B8 16G on | llama-27b-nccl-phb | qwen-27b | requested | passed | 66 | generation | 128 | 5 | 18.27 | — |
| B8 16G on | llama-matrix | qwen | default | passed | 29 | prompt | 512 | 3 | 12,936.25 | — |
| B8 16G on | llama-matrix | qwen | default | passed | 29 | generation | 128 | 3 | 316.05 | — |
| B8 16G on | llama-matrix | qwen | requested | passed | 29 | prompt | 512 | 3 | 12,957.21 | — |
| B8 16G on | llama-matrix | qwen | requested | passed | 29 | generation | 128 | 3 | 314.97 | — |
| B8 16G on | llama-matrix | stories | default | passed | 7 | prompt | 128 | 15 | 112,587.55 | — |
| B8 16G on | llama-matrix | stories | default | passed | 7 | generation | 64 | 15 | 3,520.41 | — |
| B8 16G on | llama-matrix | stories | requested | passed | 7 | prompt | 128 | 15 | 114,918.07 | — |
| B8 16G on | llama-matrix | stories | requested | passed | 7 | generation | 64 | 15 | 3,591.10 | — |
| B8 16G on | llama-matrix | stories-text | default | passed | — | — | — | 0 | — | 31 decode evaluations |
| B8 16G on | llama-matrix | stories-text | requested | passed | — | — | — | 0 | — | 31 decode evaluations |
| B8 16G on | llama-nccl-off | qwen-nccl-off | default | passed | 29 | prompt | 512 | 3 | 11,861.79 | — |
| B8 16G on | llama-nccl-off | qwen-nccl-off | default | passed | 29 | generation | 128 | 3 | 314.34 | — |
| B8 16G on | llama-qwen-27b | qwen-27b | default | passed | 66 | prompt | 512 | 5 | 941.38 | — |
| B8 16G on | llama-qwen-27b | qwen-27b | default | passed | 66 | generation | 128 | 5 | 18.23 | — |
| B8 16G on | llama-qwen-27b | qwen-27b | requested | passed | 66 | prompt | 512 | 5 | 935.73 | — |
| B8 16G on | llama-qwen-27b | qwen-27b | requested | passed | 66 | generation | 128 | 5 | 18.24 | — |
| B8 16G on | llama-qwen-27b-nccl-off | qwen-27b-nccl-off | default | passed | 66 | prompt | 512 | 5 | 938.06 | — |
| B8 16G on | llama-qwen-27b-nccl-off | qwen-27b-nccl-off | default | passed | 66 | generation | 128 | 5 | 18.24 | — |
| B8 16G on | llama-scratch-mapping | qwen | default | passed | 29 | prompt | 512 | 3 | 13,136.52 | — |
| B8 16G on | llama-scratch-mapping | qwen | default | passed | 29 | generation | 128 | 3 | 312.33 | — |
| B8 16G off | llama-matrix | qwen | default | passed | 29 | prompt | 512 | 3 | 13,171.21 | — |
| B8 16G off | llama-matrix | qwen | default | passed | 29 | generation | 128 | 3 | 311.88 | — |
| B8 16G off | llama-matrix | qwen | requested | passed | 29 | prompt | 512 | 3 | 13,192.20 | — |
| B8 16G off | llama-matrix | qwen | requested | passed | 29 | generation | 128 | 3 | 312.28 | — |
| B8 16G off | llama-matrix | stories | default | passed | 7 | prompt | 128 | 15 | 101,778.50 | — |
| B8 16G off | llama-matrix | stories | default | passed | 7 | generation | 64 | 15 | 3,323.91 | — |
| B8 16G off | llama-matrix | stories | requested | passed | 7 | prompt | 128 | 15 | 110,718.12 | — |
| B8 16G off | llama-matrix | stories | requested | passed | 7 | generation | 64 | 15 | 3,363.97 | — |
| B8 16G off | llama-matrix | stories-text | default | passed | — | — | — | 0 | — | 31 decode evaluations |
| B8 16G off | llama-matrix | stories-text | requested | passed | — | — | — | 0 | — | 31 decode evaluations |
| B8 16G off | llama-nccl-off | qwen-nccl-off | default | passed | 29 | prompt | 512 | 3 | 12,670.27 | — |
| B8 16G off | llama-nccl-off | qwen-nccl-off | default | passed | 29 | generation | 128 | 3 | 312.79 | — |
| B8 16G off | llama-qwen-27b | qwen-27b | default | passed | 66 | prompt | 512 | 5 | 938.09 | — |
| B8 16G off | llama-qwen-27b | qwen-27b | default | passed | 66 | generation | 128 | 5 | 18.26 | — |
| B8 16G off | llama-qwen-27b | qwen-27b | requested | passed | 66 | prompt | 512 | 5 | 937.36 | — |
| B8 16G off | llama-qwen-27b | qwen-27b | requested | passed | 66 | generation | 128 | 5 | 18.25 | — |
| B8 16G off | llama-qwen-27b-nccl-off | qwen-27b-nccl-off | default | passed | 66 | prompt | 512 | 5 | 933.75 | — |
| B8 16G off | llama-qwen-27b-nccl-off | qwen-27b-nccl-off | default | passed | 66 | generation | 128 | 5 | 18.25 | — |
| PR294 16G on | llama-27b-long-prefill | qwen-27b-pp4096 | default | passed | 66 | prompt | 4096 | 5 | 1,520.50 | — |
| PR294 16G on | llama-27b-long-prefill | qwen-27b-pp16384 | default | passed | 66 | prompt | 16384 | 5 | 1,554.01 | — |
| PR294 16G on | llama-matrix | qwen | default | passed | 29 | prompt | 512 | 3 | 11,951.49 | — |
| PR294 16G on | llama-matrix | qwen | default | passed | 29 | generation | 128 | 3 | 312.75 | — |
| PR294 16G on | llama-matrix | qwen | requested | passed | 29 | prompt | 512 | 3 | 11,854.21 | — |
| PR294 16G on | llama-matrix | qwen | requested | passed | 29 | generation | 128 | 3 | 313.57 | — |
| PR294 16G on | llama-matrix | stories | default | passed | 7 | prompt | 128 | 15 | 106,793.75 | — |
| PR294 16G on | llama-matrix | stories | default | passed | 7 | generation | 64 | 15 | 3,376.88 | — |
| PR294 16G on | llama-matrix | stories | requested | passed | 7 | prompt | 128 | 15 | 114,595.02 | — |
| PR294 16G on | llama-matrix | stories | requested | passed | 7 | generation | 64 | 15 | 3,550.71 | — |
| PR294 16G on | llama-matrix | stories-text | default | passed | — | — | — | 0 | — | 31 decode evaluations |
| PR294 16G on | llama-matrix | stories-text | requested | passed | — | — | — | 0 | — | 31 decode evaluations |
| PR294 16G on | llama-nccl-off | qwen-nccl-off | default | passed | 29 | prompt | 512 | 3 | 11,672.79 | — |
| PR294 16G on | llama-nccl-off | qwen-nccl-off | default | passed | 29 | generation | 128 | 3 | 312.49 | — |
| PR294 16G on | llama-qwen-27b | qwen-27b | default | passed | 66 | prompt | 512 | 5 | 952.06 | — |
| PR294 16G on | llama-qwen-27b | qwen-27b | default | passed | 66 | generation | 128 | 5 | 18.25 | — |
| PR294 16G on | llama-qwen-27b | qwen-27b | requested | passed | 66 | prompt | 512 | 5 | 933.45 | — |
| PR294 16G on | llama-qwen-27b | qwen-27b | requested | passed | 66 | generation | 128 | 5 | 18.24 | — |
| PR294 16G on | llama-qwen-27b-nccl-off | qwen-27b-nccl-off | default | passed | 66 | prompt | 512 | 5 | 927.67 | — |
| PR294 16G on | llama-qwen-27b-nccl-off | qwen-27b-nccl-off | default | passed | 66 | generation | 128 | 5 | 18.26 | — |
| PR294 16G on | llama-scratch-mapping | qwen | default | passed | 29 | prompt | 512 | 3 | 11,528.24 | — |
| PR294 16G on | llama-scratch-mapping | qwen | default | passed | 29 | generation | 128 | 3 | 314.99 | — |
| PR294 16G off | llama-27b-long-prefill | qwen-27b-pp4096 | default | passed | 66 | prompt | 4096 | 5 | 1,523.20 | — |
| PR294 16G off | llama-27b-long-prefill | qwen-27b-pp16384 | default | passed | 66 | prompt | 16384 | 5 | 1,549.44 | — |
| PR294 16G off | llama-matrix | qwen | default | passed | 29 | prompt | 512 | 3 | 10,874.57 | — |
| PR294 16G off | llama-matrix | qwen | default | passed | 29 | generation | 128 | 3 | 315.34 | — |
| PR294 16G off | llama-matrix | qwen | requested | passed | 29 | prompt | 512 | 3 | 12,810.14 | — |
| PR294 16G off | llama-matrix | qwen | requested | passed | 29 | generation | 128 | 3 | 312.89 | — |
| PR294 16G off | llama-matrix | stories | default | passed | 7 | prompt | 128 | 15 | 113,180.29 | — |
| PR294 16G off | llama-matrix | stories | default | passed | 7 | generation | 64 | 15 | 3,452.69 | — |
| PR294 16G off | llama-matrix | stories | requested | passed | 7 | prompt | 128 | 15 | 109,683.23 | — |
| PR294 16G off | llama-matrix | stories | requested | passed | 7 | generation | 64 | 15 | 3,384.83 | — |
| PR294 16G off | llama-matrix | stories-text | default | passed | — | — | — | 0 | — | 31 decode evaluations |
| PR294 16G off | llama-matrix | stories-text | requested | passed | — | — | — | 0 | — | 31 decode evaluations |
| PR294 16G off | llama-nccl-off | qwen-nccl-off | default | passed | 29 | prompt | 512 | 3 | 12,714.21 | — |
| PR294 16G off | llama-nccl-off | qwen-nccl-off | default | passed | 29 | generation | 128 | 3 | 313.18 | — |
| PR294 16G off | llama-qwen-27b | qwen-27b | default | passed | 66 | prompt | 512 | 5 | 938.29 | — |
| PR294 16G off | llama-qwen-27b | qwen-27b | default | passed | 66 | generation | 128 | 5 | 18.26 | — |
| PR294 16G off | llama-qwen-27b | qwen-27b | requested | passed | 66 | prompt | 512 | 5 | 949.69 | — |
| PR294 16G off | llama-qwen-27b | qwen-27b | requested | passed | 66 | generation | 128 | 5 | 18.27 | — |
| PR294 16G off | llama-qwen-27b-nccl-off | qwen-27b-nccl-off | default | passed | 66 | prompt | 512 | 5 | 934.04 | — |
| PR294 16G off | llama-qwen-27b-nccl-off | qwen-27b-nccl-off | default | passed | 66 | generation | 128 | 5 | 18.26 | — |
| Stock 16G | llama-27b-long-prefill | qwen-27b-pp4096 | default | passed | 66 | prompt | 4096 | 5 | 1,524.61 | — |
| Stock 16G | llama-27b-long-prefill | qwen-27b-pp16384 | default | passed | 66 | prompt | 16384 | 5 | 1,553.27 | — |
| Stock 16G | llama-matrix | qwen | default | passed | 29 | prompt | 512 | 3 | 12,832.42 | — |
| Stock 16G | llama-matrix | qwen | default | passed | 29 | generation | 128 | 3 | 314.69 | — |
| Stock 16G | llama-matrix | qwen | requested | passed | 29 | prompt | 512 | 3 | 12,740.32 | — |
| Stock 16G | llama-matrix | qwen | requested | passed | 29 | generation | 128 | 3 | 316.67 | — |
| Stock 16G | llama-matrix | stories | default | passed | 7 | prompt | 128 | 15 | 108,191.54 | — |
| Stock 16G | llama-matrix | stories | default | passed | 7 | generation | 64 | 15 | 3,512.48 | — |
| Stock 16G | llama-matrix | stories | requested | passed | 7 | prompt | 128 | 15 | 114,413.51 | — |
| Stock 16G | llama-matrix | stories | requested | passed | 7 | generation | 64 | 15 | 3,479.87 | — |
| Stock 16G | llama-matrix | stories-text | default | passed | — | — | — | 0 | — | 31 decode evaluations |
| Stock 16G | llama-matrix | stories-text | requested | passed | — | — | — | 0 | — | 31 decode evaluations |
| Stock 16G | llama-nccl-off | qwen-nccl-off | default | passed | 29 | prompt | 512 | 3 | 13,374.20 | — |
| Stock 16G | llama-nccl-off | qwen-nccl-off | default | passed | 29 | generation | 128 | 3 | 311.55 | — |
| Stock 16G | llama-qwen-27b | qwen-27b | default | passed | 66 | prompt | 512 | 5 | 946.79 | — |
| Stock 16G | llama-qwen-27b | qwen-27b | default | passed | 66 | generation | 128 | 5 | 18.25 | — |
| Stock 16G | llama-qwen-27b | qwen-27b | requested | passed | 66 | prompt | 512 | 5 | 941.33 | — |
| Stock 16G | llama-qwen-27b | qwen-27b | requested | passed | 66 | generation | 128 | 5 | 18.25 | — |
| Stock 16G | llama-qwen-27b-nccl-off | qwen-27b-nccl-off | default | passed | 66 | prompt | 512 | 5 | 937.01 | — |
| Stock 16G | llama-qwen-27b-nccl-off | qwen-27b-nccl-off | default | passed | 66 | generation | 128 | 5 | 18.26 | — |
| PR383 on PR294 16G off | llama-27b-long-prefill | qwen-27b-pp4096 | default | passed | 66 | prompt | 4096 | 5 | 1,539.40 | — |
| PR383 on PR294 16G off | llama-27b-long-prefill | qwen-27b-pp16384 | default | passed | 66 | prompt | 16384 | 5 | 1,552.40 | — |
| PR383 on PR294 16G off | llama-qwen-27b | qwen-27b | default | passed | 66 | prompt | 512 | 5 | 948.30 | — |
| PR383 on PR294 16G off | llama-qwen-27b | qwen-27b | default | passed | 66 | generation | 128 | 5 | 18.28 | — |
| PR383 on PR294 16G off | llama-qwen-27b | qwen-27b | requested | passed | 66 | prompt | 512 | 5 | 941.21 | — |
| PR383 on PR294 16G off | llama-qwen-27b | qwen-27b | requested | passed | 66 | generation | 128 | 5 | 18.27 | — |
| B7 256M | llama-split | qwen | requested | failed | — | — | — | 0 | — | No completed llama-bench sample |
| B7 256M | llama-split-app-default | qwen | default | failed | — | — | — | 0 | — | No completed llama-bench sample |
| B7 256M | stories-default-repeat | stories | default | passed | — | prompt | 128 | 15 | 105,836.99 | — |
| B7 256M | stories-default-repeat | stories | default | passed | — | generation | 64 | 15 | 3,441.12 | — |
| B7 256M | stories-default-repeat | stories-text | default | passed | — | — | — | 0 | — | Fixed-input text check |
| B7 256M | stories-split-app-default | stories | default | passed | — | prompt | 128 | 3 | 90,872.75 | — |
| B7 256M | stories-split-app-default | stories | default | passed | — | generation | 64 | 3 | 3,024.60 | — |
| B7 256M | stories-split-peer-request | stories | requested | failed | — | — | — | 0 | — | No completed llama-bench sample |

## NCCL all-reduce

| Configuration | NCCL policy | Transport | Outcome | Bytes per GPU | Buffer mode | Time us | Algorithm GB/s | Bus GB/s | Wrong elements | Run |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Stock 256M | automatic | SHM/direct | passed | 262144 | out_of_place | 95.13 | 2.76 | 2.76 | 0.00 | nccl |
| Stock 256M | automatic | SHM/direct | passed | 262144 | in_place | 95.90 | 2.73 | 2.73 | 0.00 | nccl |
| Stock 256M | automatic | SHM/direct | passed | 1048576 | out_of_place | 307.11 | 3.41 | 3.41 | 0.00 | nccl |
| Stock 256M | automatic | SHM/direct | passed | 1048576 | in_place | 303.12 | 3.46 | 3.46 | 0.00 | nccl |
| Stock 256M | automatic | SHM/direct | passed | 4194304 | out_of_place | 1,159.61 | 3.62 | 3.62 | 0.00 | nccl |
| Stock 256M | automatic | SHM/direct | passed | 4194304 | in_place | 1,143.36 | 3.67 | 3.67 | 0.00 | nccl |
| Stock 256M | automatic | SHM/direct | passed | 16777216 | out_of_place | 4,575.08 | 3.67 | 3.67 | 0.00 | nccl |
| Stock 256M | automatic | SHM/direct | passed | 16777216 | in_place | 4,690.78 | 3.58 | 3.58 | 0.00 | nccl |
| Stock 256M | automatic | SHM/direct | passed | 67108864 | out_of_place | 18,118.20 | 3.70 | 3.70 | 0.00 | nccl |
| Stock 256M | automatic | SHM/direct | passed | 67108864 | in_place | 18,019.80 | 3.72 | 3.72 | 0.00 | nccl |
| Stock 256M | automatic | SHM/direct | passed | 268435456 | out_of_place | 73,163.12 | 3.67 | 3.67 | 0.00 | nccl |
| Stock 256M | automatic | SHM/direct | passed | 268435456 | in_place | 71,819.38 | 3.74 | 3.74 | 0.00 | nccl |
| Stock 256M | disabled | SHM/direct | passed | 262144 | out_of_place | 95.87 | 2.73 | 2.73 | 0.00 | nccl |
| Stock 256M | disabled | SHM/direct | passed | 262144 | in_place | 92.76 | 2.83 | 2.83 | 0.00 | nccl |
| Stock 256M | disabled | SHM/direct | passed | 1048576 | out_of_place | 306.28 | 3.42 | 3.42 | 0.00 | nccl |
| Stock 256M | disabled | SHM/direct | passed | 1048576 | in_place | 301.26 | 3.48 | 3.48 | 0.00 | nccl |
| Stock 256M | disabled | SHM/direct | passed | 4194304 | out_of_place | 1,154.72 | 3.63 | 3.63 | 0.00 | nccl |
| Stock 256M | disabled | SHM/direct | passed | 4194304 | in_place | 1,169.48 | 3.59 | 3.59 | 0.00 | nccl |
| Stock 256M | disabled | SHM/direct | passed | 16777216 | out_of_place | 4,609.60 | 3.64 | 3.64 | 0.00 | nccl |
| Stock 256M | disabled | SHM/direct | passed | 16777216 | in_place | 4,787.91 | 3.50 | 3.50 | 0.00 | nccl |
| Stock 256M | disabled | SHM/direct | passed | 67108864 | out_of_place | 18,714.45 | 3.59 | 3.59 | 0.00 | nccl |
| Stock 256M | disabled | SHM/direct | passed | 67108864 | in_place | 18,548.85 | 3.62 | 3.62 | 0.00 | nccl |
| Stock 256M | disabled | SHM/direct | passed | 268435456 | out_of_place | 72,730.76 | 3.69 | 3.69 | 0.00 | nccl |
| Stock 256M | disabled | SHM/direct | passed | 268435456 | in_place | 74,806.06 | 3.59 | 3.59 | 0.00 | nccl |
| B8 16G on | automatic | SHM/direct | passed | 262144 | out_of_place | 100.14 | 2.62 | 2.62 | 0.00 | nccl |
| B8 16G on | automatic | SHM/direct | passed | 262144 | in_place | 97.98 | 2.68 | 2.68 | 0.00 | nccl |
| B8 16G on | automatic | SHM/direct | passed | 1048576 | out_of_place | 316.31 | 3.32 | 3.32 | 0.00 | nccl |
| B8 16G on | automatic | SHM/direct | passed | 1048576 | in_place | 330.50 | 3.17 | 3.17 | 0.00 | nccl |
| B8 16G on | automatic | SHM/direct | passed | 4194304 | out_of_place | 1,250.16 | 3.36 | 3.36 | 0.00 | nccl |
| B8 16G on | automatic | SHM/direct | passed | 4194304 | in_place | 1,212.08 | 3.46 | 3.46 | 0.00 | nccl |
| B8 16G on | automatic | SHM/direct | passed | 16777216 | out_of_place | 4,730.66 | 3.55 | 3.55 | 0.00 | nccl |
| B8 16G on | automatic | SHM/direct | passed | 16777216 | in_place | 4,769.22 | 3.52 | 3.52 | 0.00 | nccl |
| B8 16G on | automatic | SHM/direct | passed | 67108864 | out_of_place | 18,634.46 | 3.60 | 3.60 | 0.00 | nccl |
| B8 16G on | automatic | SHM/direct | passed | 67108864 | in_place | 18,691.24 | 3.59 | 3.59 | 0.00 | nccl |
| B8 16G on | automatic | SHM/direct | passed | 268435456 | out_of_place | 76,325.96 | 3.52 | 3.52 | 0.00 | nccl |
| B8 16G on | automatic | SHM/direct | passed | 268435456 | in_place | 75,903.06 | 3.54 | 3.54 | 0.00 | nccl |
| B8 16G on | disabled | SHM/direct | passed | 262144 | out_of_place | 99.71 | 2.63 | 2.63 | 0.00 | nccl |
| B8 16G on | disabled | SHM/direct | passed | 262144 | in_place | 100.25 | 2.61 | 2.61 | 0.00 | nccl |
| B8 16G on | disabled | SHM/direct | passed | 1048576 | out_of_place | 302.25 | 3.47 | 3.47 | 0.00 | nccl |
| B8 16G on | disabled | SHM/direct | passed | 1048576 | in_place | 303.03 | 3.46 | 3.46 | 0.00 | nccl |
| B8 16G on | disabled | SHM/direct | passed | 4194304 | out_of_place | 1,179.94 | 3.55 | 3.55 | 0.00 | nccl |
| B8 16G on | disabled | SHM/direct | passed | 4194304 | in_place | 1,146.51 | 3.66 | 3.66 | 0.00 | nccl |
| B8 16G on | disabled | SHM/direct | passed | 16777216 | out_of_place | 4,688.51 | 3.58 | 3.58 | 0.00 | nccl |
| B8 16G on | disabled | SHM/direct | passed | 16777216 | in_place | 4,654.36 | 3.60 | 3.60 | 0.00 | nccl |
| B8 16G on | disabled | SHM/direct | passed | 67108864 | out_of_place | 18,574.15 | 3.61 | 3.61 | 0.00 | nccl |
| B8 16G on | disabled | SHM/direct | passed | 67108864 | in_place | 18,553.30 | 3.62 | 3.62 | 0.00 | nccl |
| B8 16G on | disabled | SHM/direct | passed | 268435456 | out_of_place | 75,787.31 | 3.54 | 3.54 | 0.00 | nccl |
| B8 16G on | disabled | SHM/direct | passed | 268435456 | in_place | 75,739.25 | 3.54 | 3.54 | 0.00 | nccl |
| B8 16G on | phb | P2P/direct | passed | 262144 | out_of_place | 68.25 | 3.84 | 3.84 | 0.00 | nccl-phb |
| B8 16G on | phb | P2P/direct | passed | 262144 | in_place | 67.91 | 3.86 | 3.86 | 0.00 | nccl-phb |
| B8 16G on | phb | P2P/direct | passed | 1048576 | out_of_place | 222.48 | 4.71 | 4.71 | 0.00 | nccl-phb |
| B8 16G on | phb | P2P/direct | passed | 1048576 | in_place | 222.79 | 4.71 | 4.71 | 0.00 | nccl-phb |
| B8 16G on | phb | P2P/direct | passed | 4194304 | out_of_place | 840.96 | 4.99 | 4.99 | 0.00 | nccl-phb |
| B8 16G on | phb | P2P/direct | passed | 4194304 | in_place | 839.19 | 5.00 | 5.00 | 0.00 | nccl-phb |
| B8 16G on | phb | P2P/direct | passed | 16777216 | out_of_place | 3,338.22 | 5.03 | 5.03 | 0.00 | nccl-phb |
| B8 16G on | phb | P2P/direct | passed | 16777216 | in_place | 3,330.95 | 5.04 | 5.04 | 0.00 | nccl-phb |
| B8 16G on | phb | P2P/direct | passed | 67108864 | out_of_place | 13,161.58 | 5.10 | 5.10 | 0.00 | nccl-phb |
| B8 16G on | phb | P2P/direct | passed | 67108864 | in_place | 13,138.15 | 5.11 | 5.11 | 0.00 | nccl-phb |
| B8 16G on | phb | P2P/direct | passed | 268435456 | out_of_place | 52,314.23 | 5.13 | 5.13 | 0.00 | nccl-phb |
| B8 16G on | phb | P2P/direct | passed | 268435456 | in_place | 52,302.99 | 5.13 | 5.13 | 0.00 | nccl-phb |
| B8 16G off | automatic | SHM/direct | passed | 262144 | out_of_place | 97.95 | 2.68 | 2.68 | 0.00 | nccl |
| B8 16G off | automatic | SHM/direct | passed | 262144 | in_place | 101.18 | 2.59 | 2.59 | 0.00 | nccl |
| B8 16G off | automatic | SHM/direct | passed | 1048576 | out_of_place | 312.41 | 3.36 | 3.36 | 0.00 | nccl |
| B8 16G off | automatic | SHM/direct | passed | 1048576 | in_place | 305.77 | 3.43 | 3.43 | 0.00 | nccl |
| B8 16G off | automatic | SHM/direct | passed | 4194304 | out_of_place | 1,222.07 | 3.43 | 3.43 | 0.00 | nccl |
| B8 16G off | automatic | SHM/direct | passed | 4194304 | in_place | 1,233.84 | 3.40 | 3.40 | 0.00 | nccl |
| B8 16G off | automatic | SHM/direct | passed | 16777216 | out_of_place | 4,755.68 | 3.53 | 3.53 | 0.00 | nccl |
| B8 16G off | automatic | SHM/direct | passed | 16777216 | in_place | 4,821.42 | 3.48 | 3.48 | 0.00 | nccl |
| B8 16G off | automatic | SHM/direct | passed | 67108864 | out_of_place | 18,721.76 | 3.58 | 3.58 | 0.00 | nccl |
| B8 16G off | automatic | SHM/direct | passed | 67108864 | in_place | 19,106.69 | 3.51 | 3.51 | 0.00 | nccl |
| B8 16G off | automatic | SHM/direct | passed | 268435456 | out_of_place | 75,308.08 | 3.56 | 3.56 | 0.00 | nccl |
| B8 16G off | automatic | SHM/direct | passed | 268435456 | in_place | 76,031.62 | 3.53 | 3.53 | 0.00 | nccl |
| B8 16G off | disabled | SHM/direct | passed | 262144 | out_of_place | 97.69 | 2.68 | 2.68 | 0.00 | nccl |
| B8 16G off | disabled | SHM/direct | passed | 262144 | in_place | 96.30 | 2.72 | 2.72 | 0.00 | nccl |
| B8 16G off | disabled | SHM/direct | passed | 1048576 | out_of_place | 328.58 | 3.19 | 3.19 | 0.00 | nccl |
| B8 16G off | disabled | SHM/direct | passed | 1048576 | in_place | 322.26 | 3.25 | 3.25 | 0.00 | nccl |
| B8 16G off | disabled | SHM/direct | passed | 4194304 | out_of_place | 1,190.80 | 3.52 | 3.52 | 0.00 | nccl |
| B8 16G off | disabled | SHM/direct | passed | 4194304 | in_place | 1,217.95 | 3.44 | 3.44 | 0.00 | nccl |
| B8 16G off | disabled | SHM/direct | passed | 16777216 | out_of_place | 4,708.61 | 3.56 | 3.56 | 0.00 | nccl |
| B8 16G off | disabled | SHM/direct | passed | 16777216 | in_place | 4,683.52 | 3.58 | 3.58 | 0.00 | nccl |
| B8 16G off | disabled | SHM/direct | passed | 67108864 | out_of_place | 18,856.55 | 3.56 | 3.56 | 0.00 | nccl |
| B8 16G off | disabled | SHM/direct | passed | 67108864 | in_place | 18,762.68 | 3.58 | 3.58 | 0.00 | nccl |
| B8 16G off | disabled | SHM/direct | passed | 268435456 | out_of_place | 75,881.20 | 3.54 | 3.54 | 0.00 | nccl |
| B8 16G off | disabled | SHM/direct | passed | 268435456 | in_place | 75,601.67 | 3.55 | 3.55 | 0.00 | nccl |
| B8 16G off | phb | SHM/direct | passed | 262144 | out_of_place | 113.14 | 2.32 | 2.32 | 0.00 | nccl-phb |
| B8 16G off | phb | SHM/direct | passed | 262144 | in_place | 98.77 | 2.65 | 2.65 | 0.00 | nccl-phb |
| B8 16G off | phb | SHM/direct | passed | 1048576 | out_of_place | 329.59 | 3.18 | 3.18 | 0.00 | nccl-phb |
| B8 16G off | phb | SHM/direct | passed | 1048576 | in_place | 328.29 | 3.19 | 3.19 | 0.00 | nccl-phb |
| B8 16G off | phb | SHM/direct | passed | 4194304 | out_of_place | 1,267.50 | 3.31 | 3.31 | 0.00 | nccl-phb |
| B8 16G off | phb | SHM/direct | passed | 4194304 | in_place | 1,215.65 | 3.45 | 3.45 | 0.00 | nccl-phb |
| B8 16G off | phb | SHM/direct | passed | 16777216 | out_of_place | 4,794.89 | 3.50 | 3.50 | 0.00 | nccl-phb |
| B8 16G off | phb | SHM/direct | passed | 16777216 | in_place | 4,894.77 | 3.43 | 3.43 | 0.00 | nccl-phb |
| B8 16G off | phb | SHM/direct | passed | 67108864 | out_of_place | 19,258.54 | 3.48 | 3.48 | 0.00 | nccl-phb |
| B8 16G off | phb | SHM/direct | passed | 67108864 | in_place | 19,489.56 | 3.44 | 3.44 | 0.00 | nccl-phb |
| B8 16G off | phb | SHM/direct | passed | 268435456 | out_of_place | 77,643.43 | 3.46 | 3.46 | 0.00 | nccl-phb |
| B8 16G off | phb | SHM/direct | passed | 268435456 | in_place | 78,581.80 | 3.42 | 3.42 | 0.00 | nccl-phb |
| B8 16G off | phb | SHM/direct | passed | 262144 | out_of_place | 98.15 | 2.67 | 2.67 | 0.00 | nccl-phb-idle |
| B8 16G off | phb | SHM/direct | passed | 262144 | in_place | 102.34 | 2.56 | 2.56 | 0.00 | nccl-phb-idle |
| B8 16G off | phb | SHM/direct | passed | 1048576 | out_of_place | 325.91 | 3.22 | 3.22 | 0.00 | nccl-phb-idle |
| B8 16G off | phb | SHM/direct | passed | 1048576 | in_place | 329.42 | 3.18 | 3.18 | 0.00 | nccl-phb-idle |
| B8 16G off | phb | SHM/direct | passed | 4194304 | out_of_place | 1,208.53 | 3.47 | 3.47 | 0.00 | nccl-phb-idle |
| B8 16G off | phb | SHM/direct | passed | 4194304 | in_place | 1,203.66 | 3.48 | 3.48 | 0.00 | nccl-phb-idle |
| B8 16G off | phb | SHM/direct | passed | 16777216 | out_of_place | 4,819.45 | 3.48 | 3.48 | 0.00 | nccl-phb-idle |
| B8 16G off | phb | SHM/direct | passed | 16777216 | in_place | 4,774.54 | 3.51 | 3.51 | 0.00 | nccl-phb-idle |
| B8 16G off | phb | SHM/direct | passed | 67108864 | out_of_place | 19,414.40 | 3.46 | 3.46 | 0.00 | nccl-phb-idle |
| B8 16G off | phb | SHM/direct | passed | 67108864 | in_place | 19,231.45 | 3.49 | 3.49 | 0.00 | nccl-phb-idle |
| B8 16G off | phb | SHM/direct | passed | 268435456 | out_of_place | 76,967.61 | 3.49 | 3.49 | 0.00 | nccl-phb-idle |
| B8 16G off | phb | SHM/direct | passed | 268435456 | in_place | 76,914.01 | 3.49 | 3.49 | 0.00 | nccl-phb-idle |
| PR294 16G on | automatic | SHM/direct | passed | 262144 | out_of_place | 109.13 | 2.40 | 2.40 | 0.00 | nccl |
| PR294 16G on | automatic | SHM/direct | passed | 262144 | in_place | 107.14 | 2.45 | 2.45 | 0.00 | nccl |
| PR294 16G on | automatic | SHM/direct | passed | 1048576 | out_of_place | 329.41 | 3.18 | 3.18 | 0.00 | nccl |
| PR294 16G on | automatic | SHM/direct | passed | 1048576 | in_place | 326.70 | 3.21 | 3.21 | 0.00 | nccl |
| PR294 16G on | automatic | SHM/direct | passed | 4194304 | out_of_place | 1,220.99 | 3.44 | 3.44 | 0.00 | nccl |
| PR294 16G on | automatic | SHM/direct | passed | 4194304 | in_place | 1,192.77 | 3.52 | 3.52 | 0.00 | nccl |
| PR294 16G on | automatic | SHM/direct | passed | 16777216 | out_of_place | 4,900.69 | 3.42 | 3.42 | 0.00 | nccl |
| PR294 16G on | automatic | SHM/direct | passed | 16777216 | in_place | 4,687.82 | 3.58 | 3.58 | 0.00 | nccl |
| PR294 16G on | automatic | SHM/direct | passed | 67108864 | out_of_place | 18,734.03 | 3.58 | 3.58 | 0.00 | nccl |
| PR294 16G on | automatic | SHM/direct | passed | 67108864 | in_place | 19,336.63 | 3.47 | 3.47 | 0.00 | nccl |
| PR294 16G on | automatic | SHM/direct | passed | 268435456 | out_of_place | 77,152.29 | 3.48 | 3.48 | 0.00 | nccl |
| PR294 16G on | automatic | SHM/direct | passed | 268435456 | in_place | 76,241.34 | 3.52 | 3.52 | 0.00 | nccl |
| PR294 16G on | disabled | SHM/direct | passed | 262144 | out_of_place | 98.86 | 2.65 | 2.65 | 0.00 | nccl |
| PR294 16G on | disabled | SHM/direct | passed | 262144 | in_place | 98.84 | 2.65 | 2.65 | 0.00 | nccl |
| PR294 16G on | disabled | SHM/direct | passed | 1048576 | out_of_place | 330.92 | 3.17 | 3.17 | 0.00 | nccl |
| PR294 16G on | disabled | SHM/direct | passed | 1048576 | in_place | 314.26 | 3.34 | 3.34 | 0.00 | nccl |
| PR294 16G on | disabled | SHM/direct | passed | 4194304 | out_of_place | 1,189.92 | 3.52 | 3.52 | 0.00 | nccl |
| PR294 16G on | disabled | SHM/direct | passed | 4194304 | in_place | 1,188.17 | 3.53 | 3.53 | 0.00 | nccl |
| PR294 16G on | disabled | SHM/direct | passed | 16777216 | out_of_place | 4,908.60 | 3.42 | 3.42 | 0.00 | nccl |
| PR294 16G on | disabled | SHM/direct | passed | 16777216 | in_place | 4,731.39 | 3.55 | 3.55 | 0.00 | nccl |
| PR294 16G on | disabled | SHM/direct | passed | 67108864 | out_of_place | 18,991.11 | 3.53 | 3.53 | 0.00 | nccl |
| PR294 16G on | disabled | SHM/direct | passed | 67108864 | in_place | 18,499.76 | 3.63 | 3.63 | 0.00 | nccl |
| PR294 16G on | disabled | SHM/direct | passed | 268435456 | out_of_place | 75,143.56 | 3.57 | 3.57 | 0.00 | nccl |
| PR294 16G on | disabled | SHM/direct | passed | 268435456 | in_place | 74,818.32 | 3.59 | 3.59 | 0.00 | nccl |
| PR294 16G on | phb | P2P/direct | passed | 262144 | out_of_place | 67.65 | 3.88 | 3.88 | 0.00 | nccl-phb |
| PR294 16G on | phb | P2P/direct | passed | 262144 | in_place | 68.01 | 3.85 | 3.85 | 0.00 | nccl-phb |
| PR294 16G on | phb | P2P/direct | passed | 1048576 | out_of_place | 221.11 | 4.74 | 4.74 | 0.00 | nccl-phb |
| PR294 16G on | phb | P2P/direct | passed | 1048576 | in_place | 221.12 | 4.74 | 4.74 | 0.00 | nccl-phb |
| PR294 16G on | phb | P2P/direct | passed | 4194304 | out_of_place | 837.06 | 5.01 | 5.01 | 0.00 | nccl-phb |
| PR294 16G on | phb | P2P/direct | passed | 4194304 | in_place | 837.40 | 5.01 | 5.01 | 0.00 | nccl-phb |
| PR294 16G on | phb | P2P/direct | passed | 16777216 | out_of_place | 3,339.52 | 5.02 | 5.02 | 0.00 | nccl-phb |
| PR294 16G on | phb | P2P/direct | passed | 16777216 | in_place | 3,333.96 | 5.03 | 5.03 | 0.00 | nccl-phb |
| PR294 16G on | phb | P2P/direct | passed | 67108864 | out_of_place | 13,155.96 | 5.10 | 5.10 | 0.00 | nccl-phb |
| PR294 16G on | phb | P2P/direct | passed | 67108864 | in_place | 13,132.92 | 5.11 | 5.11 | 0.00 | nccl-phb |
| PR294 16G on | phb | P2P/direct | passed | 268435456 | out_of_place | 52,305.49 | 5.13 | 5.13 | 0.00 | nccl-phb |
| PR294 16G on | phb | P2P/direct | passed | 268435456 | in_place | 52,303.84 | 5.13 | 5.13 | 0.00 | nccl-phb |
| PR294 16G off | automatic | SHM/direct | passed | 262144 | out_of_place | 99.36 | 2.64 | 2.64 | 0.00 | nccl |
| PR294 16G off | automatic | SHM/direct | passed | 262144 | in_place | 98.13 | 2.67 | 2.67 | 0.00 | nccl |
| PR294 16G off | automatic | SHM/direct | passed | 1048576 | out_of_place | 310.21 | 3.38 | 3.38 | 0.00 | nccl |
| PR294 16G off | automatic | SHM/direct | passed | 1048576 | in_place | 312.21 | 3.36 | 3.36 | 0.00 | nccl |
| PR294 16G off | automatic | SHM/direct | passed | 4194304 | out_of_place | 1,208.56 | 3.47 | 3.47 | 0.00 | nccl |
| PR294 16G off | automatic | SHM/direct | passed | 4194304 | in_place | 1,275.16 | 3.29 | 3.29 | 0.00 | nccl |
| PR294 16G off | automatic | SHM/direct | passed | 16777216 | out_of_place | 4,820.21 | 3.48 | 3.48 | 0.00 | nccl |
| PR294 16G off | automatic | SHM/direct | passed | 16777216 | in_place | 4,867.87 | 3.45 | 3.45 | 0.00 | nccl |
| PR294 16G off | automatic | SHM/direct | passed | 67108864 | out_of_place | 18,906.18 | 3.55 | 3.55 | 0.00 | nccl |
| PR294 16G off | automatic | SHM/direct | passed | 67108864 | in_place | 18,700.67 | 3.59 | 3.59 | 0.00 | nccl |
| PR294 16G off | automatic | SHM/direct | passed | 268435456 | out_of_place | 74,682.68 | 3.59 | 3.59 | 0.00 | nccl |
| PR294 16G off | automatic | SHM/direct | passed | 268435456 | in_place | 75,308.13 | 3.56 | 3.56 | 0.00 | nccl |
| PR294 16G off | disabled | SHM/direct | passed | 262144 | out_of_place | 101.76 | 2.58 | 2.58 | 0.00 | nccl |
| PR294 16G off | disabled | SHM/direct | passed | 262144 | in_place | 100.88 | 2.60 | 2.60 | 0.00 | nccl |
| PR294 16G off | disabled | SHM/direct | passed | 1048576 | out_of_place | 324.25 | 3.23 | 3.23 | 0.00 | nccl |
| PR294 16G off | disabled | SHM/direct | passed | 1048576 | in_place | 307.38 | 3.41 | 3.41 | 0.00 | nccl |
| PR294 16G off | disabled | SHM/direct | passed | 4194304 | out_of_place | 1,204.15 | 3.48 | 3.48 | 0.00 | nccl |
| PR294 16G off | disabled | SHM/direct | passed | 4194304 | in_place | 1,218.07 | 3.44 | 3.44 | 0.00 | nccl |
| PR294 16G off | disabled | SHM/direct | passed | 16777216 | out_of_place | 4,780.78 | 3.51 | 3.51 | 0.00 | nccl |
| PR294 16G off | disabled | SHM/direct | passed | 16777216 | in_place | 4,705.20 | 3.57 | 3.57 | 0.00 | nccl |
| PR294 16G off | disabled | SHM/direct | passed | 67108864 | out_of_place | 18,984.02 | 3.54 | 3.54 | 0.00 | nccl |
| PR294 16G off | disabled | SHM/direct | passed | 67108864 | in_place | 18,815.45 | 3.57 | 3.57 | 0.00 | nccl |
| PR294 16G off | disabled | SHM/direct | passed | 268435456 | out_of_place | 75,444.14 | 3.56 | 3.56 | 0.00 | nccl |
| PR294 16G off | disabled | SHM/direct | passed | 268435456 | in_place | 74,966.01 | 3.58 | 3.58 | 0.00 | nccl |
| PR294 16G off | phb | SHM/direct | passed | 262144 | out_of_place | 102.64 | 2.55 | 2.55 | 0.00 | nccl-phb |
| PR294 16G off | phb | SHM/direct | passed | 262144 | in_place | 106.71 | 2.46 | 2.46 | 0.00 | nccl-phb |
| PR294 16G off | phb | SHM/direct | passed | 1048576 | out_of_place | 318.84 | 3.29 | 3.29 | 0.00 | nccl-phb |
| PR294 16G off | phb | SHM/direct | passed | 1048576 | in_place | 320.00 | 3.28 | 3.28 | 0.00 | nccl-phb |
| PR294 16G off | phb | SHM/direct | passed | 4194304 | out_of_place | 1,209.76 | 3.47 | 3.47 | 0.00 | nccl-phb |
| PR294 16G off | phb | SHM/direct | passed | 4194304 | in_place | 1,191.02 | 3.52 | 3.52 | 0.00 | nccl-phb |
| PR294 16G off | phb | SHM/direct | passed | 16777216 | out_of_place | 4,951.76 | 3.39 | 3.39 | 0.00 | nccl-phb |
| PR294 16G off | phb | SHM/direct | passed | 16777216 | in_place | 4,783.34 | 3.51 | 3.51 | 0.00 | nccl-phb |
| PR294 16G off | phb | SHM/direct | passed | 67108864 | out_of_place | 18,818.03 | 3.57 | 3.57 | 0.00 | nccl-phb |
| PR294 16G off | phb | SHM/direct | passed | 67108864 | in_place | 18,693.26 | 3.59 | 3.59 | 0.00 | nccl-phb |
| PR294 16G off | phb | SHM/direct | passed | 268435456 | out_of_place | 76,079.19 | 3.53 | 3.53 | 0.00 | nccl-phb |
| PR294 16G off | phb | SHM/direct | passed | 268435456 | in_place | 74,163.51 | 3.62 | 3.62 | 0.00 | nccl-phb |
| Stock 16G | automatic | SHM/direct | passed | 262144 | out_of_place | 96.75 | 2.71 | 2.71 | 0.00 | nccl |
| Stock 16G | automatic | SHM/direct | passed | 262144 | in_place | 93.59 | 2.80 | 2.80 | 0.00 | nccl |
| Stock 16G | automatic | SHM/direct | passed | 1048576 | out_of_place | 312.29 | 3.36 | 3.36 | 0.00 | nccl |
| Stock 16G | automatic | SHM/direct | passed | 1048576 | in_place | 306.51 | 3.42 | 3.42 | 0.00 | nccl |
| Stock 16G | automatic | SHM/direct | passed | 4194304 | out_of_place | 1,165.32 | 3.60 | 3.60 | 0.00 | nccl |
| Stock 16G | automatic | SHM/direct | passed | 4194304 | in_place | 1,144.99 | 3.66 | 3.66 | 0.00 | nccl |
| Stock 16G | automatic | SHM/direct | passed | 16777216 | out_of_place | 4,572.17 | 3.67 | 3.67 | 0.00 | nccl |
| Stock 16G | automatic | SHM/direct | passed | 16777216 | in_place | 4,634.19 | 3.62 | 3.62 | 0.00 | nccl |
| Stock 16G | automatic | SHM/direct | passed | 67108864 | out_of_place | 18,664.41 | 3.60 | 3.60 | 0.00 | nccl |
| Stock 16G | automatic | SHM/direct | passed | 67108864 | in_place | 18,938.17 | 3.54 | 3.54 | 0.00 | nccl |
| Stock 16G | automatic | SHM/direct | passed | 268435456 | out_of_place | 74,633.66 | 3.60 | 3.60 | 0.00 | nccl |
| Stock 16G | automatic | SHM/direct | passed | 268435456 | in_place | 74,874.80 | 3.59 | 3.59 | 0.00 | nccl |
| Stock 16G | disabled | SHM/direct | passed | 262144 | out_of_place | 96.46 | 2.72 | 2.72 | 0.00 | nccl |
| Stock 16G | disabled | SHM/direct | passed | 262144 | in_place | 93.76 | 2.80 | 2.80 | 0.00 | nccl |
| Stock 16G | disabled | SHM/direct | passed | 1048576 | out_of_place | 300.37 | 3.49 | 3.49 | 0.00 | nccl |
| Stock 16G | disabled | SHM/direct | passed | 1048576 | in_place | 305.22 | 3.44 | 3.44 | 0.00 | nccl |
| Stock 16G | disabled | SHM/direct | passed | 4194304 | out_of_place | 1,142.90 | 3.67 | 3.67 | 0.00 | nccl |
| Stock 16G | disabled | SHM/direct | passed | 4194304 | in_place | 1,170.89 | 3.58 | 3.58 | 0.00 | nccl |
| Stock 16G | disabled | SHM/direct | passed | 16777216 | out_of_place | 4,836.32 | 3.47 | 3.47 | 0.00 | nccl |
| Stock 16G | disabled | SHM/direct | passed | 16777216 | in_place | 4,597.57 | 3.65 | 3.65 | 0.00 | nccl |
| Stock 16G | disabled | SHM/direct | passed | 67108864 | out_of_place | 18,579.69 | 3.61 | 3.61 | 0.00 | nccl |
| Stock 16G | disabled | SHM/direct | passed | 67108864 | in_place | 18,931.18 | 3.54 | 3.54 | 0.00 | nccl |
| Stock 16G | disabled | SHM/direct | passed | 268435456 | out_of_place | 74,063.59 | 3.62 | 3.62 | 0.00 | nccl |
| Stock 16G | disabled | SHM/direct | passed | 268435456 | in_place | 75,148.10 | 3.57 | 3.57 | 0.00 | nccl |
| Stock 16G | phb | SHM/direct | passed | 262144 | out_of_place | 102.02 | 2.57 | 2.57 | 0.00 | nccl-phb |
| Stock 16G | phb | SHM/direct | passed | 262144 | in_place | 96.43 | 2.72 | 2.72 | 0.00 | nccl-phb |
| Stock 16G | phb | SHM/direct | passed | 1048576 | out_of_place | 306.45 | 3.42 | 3.42 | 0.00 | nccl-phb |
| Stock 16G | phb | SHM/direct | passed | 1048576 | in_place | 302.82 | 3.46 | 3.46 | 0.00 | nccl-phb |
| Stock 16G | phb | SHM/direct | passed | 4194304 | out_of_place | 1,231.91 | 3.40 | 3.40 | 0.00 | nccl-phb |
| Stock 16G | phb | SHM/direct | passed | 4194304 | in_place | 1,146.14 | 3.66 | 3.66 | 0.00 | nccl-phb |
| Stock 16G | phb | SHM/direct | passed | 16777216 | out_of_place | 4,784.31 | 3.51 | 3.51 | 0.00 | nccl-phb |
| Stock 16G | phb | SHM/direct | passed | 16777216 | in_place | 4,904.41 | 3.42 | 3.42 | 0.00 | nccl-phb |
| Stock 16G | phb | SHM/direct | passed | 67108864 | out_of_place | 19,034.58 | 3.53 | 3.53 | 0.00 | nccl-phb |
| Stock 16G | phb | SHM/direct | passed | 67108864 | in_place | 18,637.40 | 3.60 | 3.60 | 0.00 | nccl-phb |
| Stock 16G | phb | SHM/direct | passed | 268435456 | out_of_place | 75,513.33 | 3.55 | 3.55 | 0.00 | nccl-phb |
| Stock 16G | phb | SHM/direct | passed | 268435456 | in_place | 75,085.67 | 3.58 | 3.58 | 0.00 | nccl-phb |

## Handoff latency

| Configuration | Run | Writer | Reader | Route | Bytes | Handoffs per batch | Batches | Median us | Min us | Max us | Data correct |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Stock 256M | stock-latency.log | 0 | 1 | host | 262144 | 200 | 6 | 101.24 | 99.80 | 106.53 | True |
| Stock 256M | stock-latency.log | 1 | 0 | host | 262144 | 200 | 6 | 98.74 | 96.94 | 102.70 | True |
| Stock 256M | stock-handoff-repeat.log | 0 | 1 | host | 262144 | 200 | 6 | 100.00 | 98.52 | 110.28 | True |
| Stock 256M | stock-handoff-repeat.log | 1 | 0 | host | 262144 | 200 | 6 | 98.53 | 97.33 | 99.89 | True |
| Stock 256M | handoff-0-host.log | 0 | 1 | host | 262144 | 200 | 6 | 95.20 | 94.88 | 96.96 | True |
| Stock 256M | handoff-1-host.log | 1 | 0 | host | 262144 | 200 | 6 | 97.22 | 96.42 | 98.92 | True |
| B7 256M | handoff-0-host.log | 0 | 1 | host | 262144 | 200 | 6 | 99.30 | 98.08 | 102.62 | True |
| B7 256M | handoff-0-peer.log | 0 | 1 | peer | 262144 | 200 | 6 | 64.90 | 63.49 | 69.02 | True |
| B7 256M | handoff-1-host.log | 1 | 0 | host | 262144 | 200 | 6 | 100.40 | 98.63 | 103.25 | True |
| B7 256M | handoff-1-peer.log | 1 | 0 | peer | 262144 | 200 | 6 | 66.63 | 64.24 | 69.34 | True |
| B8 256M off | handoff-0-host.log | 0 | 1 | host | 262144 | 200 | 6 | 99.93 | 99.13 | 105.37 | True |
| B8 256M off | handoff-1-host.log | 1 | 0 | host | 262144 | 200 | 6 | 99.91 | 96.89 | 104.53 | True |
| B8 256M on | handoff-0-host.log | 0 | 1 | host | 262144 | 200 | 6 | 99.64 | 98.26 | 102.92 | True |
| B8 256M on | handoff-0-peer.log | 0 | 1 | peer | 262144 | 200 | 6 | 67.12 | 64.62 | 69.87 | True |
| B8 256M on | handoff-1-host.log | 1 | 0 | host | 262144 | 200 | 6 | 100.68 | 98.91 | 103.14 | True |
| B8 256M on | handoff-1-peer.log | 1 | 0 | peer | 262144 | 200 | 6 | 68.75 | 67.89 | 69.27 | True |
| B8 16G on | handoff-0-host.log | 0 | 1 | host | 262144 | 200 | 6 | 99.37 | 98.78 | 100.36 | True |
| B8 16G on | handoff-0-peer.log | 0 | 1 | peer | 262144 | 200 | 6 | 65.34 | 64.82 | 67.83 | True |
| B8 16G on | handoff-1-host.log | 1 | 0 | host | 262144 | 200 | 6 | 98.35 | 97.76 | 99.50 | True |
| B8 16G on | handoff-1-peer.log | 1 | 0 | peer | 262144 | 200 | 6 | 65.92 | 64.92 | 66.39 | True |
| B8 16G off | handoff-0-host.log | 0 | 1 | host | 262144 | 200 | 6 | 100.06 | 97.85 | 101.74 | True |
| B8 16G off | handoff-1-host.log | 1 | 0 | host | 262144 | 200 | 6 | 102.25 | 99.53 | 106.38 | True |
| PR294 16G on | handoff-0-host.log | 0 | 1 | host | 262144 | 200 | 6 | 98.22 | 97.68 | 101.16 | True |
| PR294 16G on | handoff-0-peer.log | 0 | 1 | peer | 262144 | 200 | 6 | 65.66 | 65.27 | 67.83 | True |
| PR294 16G on | handoff-1-host.log | 1 | 0 | host | 262144 | 200 | 6 | 99.72 | 98.75 | 102.56 | True |
| PR294 16G on | handoff-1-peer.log | 1 | 0 | peer | 262144 | 200 | 6 | 68.52 | 66.50 | 70.37 | True |
| PR294 16G off | handoff-0-host.log | 0 | 1 | host | 262144 | 200 | 6 | 98.75 | 97.12 | 100.54 | True |
| PR294 16G off | handoff-1-host.log | 1 | 0 | host | 262144 | 200 | 6 | 98.51 | 97.92 | 101.65 | True |
| Stock 16G | handoff-0-host.log | 0 | 1 | host | 262144 | 200 | 6 | 96.85 | 96.41 | 98.09 | True |
| Stock 16G | handoff-1-host.log | 1 | 0 | host | 262144 | 200 | 6 | 99.03 | 97.72 | 99.66 | True |
| PR360 16G off | handoff-0-host.log | 0 | 1 | host | 262144 | 200 | 6 | 98.54 | 97.19 | 99.49 | True |
| PR360 16G off | handoff-1-host.log | 1 | 0 | host | 262144 | 200 | 6 | 98.98 | 97.90 | 99.64 | True |
| PR383 on PR294 16G off | handoff-0-host.log | 0 | 1 | host | 262144 | 200 | 6 | 99.54 | 98.42 | 100.17 | True |
| PR383 on PR294 16G off | handoff-1-host.log | 1 | 0 | host | 262144 | 200 | 6 | 96.86 | 95.51 | 98.48 | True |

## Copy bandwidth

| Configuration | Run | Buffer MiB | Operation | Status | Matrix row | Matrix column | Decimal GB/s | Process exit | Observation |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Stock 256M | stock-nvbandwidth-16MiB | 16 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.24 | — | — |
| Stock 256M | stock-nvbandwidth-16MiB | 16 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.78 | — | — |
| Stock 256M | stock-nvbandwidth-16MiB | 16 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.62 | — | — |
| Stock 256M | stock-nvbandwidth-16MiB | 16 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.63 | — | — |
| Stock 256M | stock-nvbandwidth-16MiB | 16 | device_to_device_memcpy_read_ce | Waived | — | — | — | — | — |
| Stock 256M | stock-nvbandwidth-16MiB | 16 | device_to_device_memcpy_write_ce | Waived | — | — | — | — | — |
| Stock 256M | stock-nvbandwidth-1MiB | 1 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.79 | — | — |
| Stock 256M | stock-nvbandwidth-1MiB | 1 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.85 | — | — |
| Stock 256M | stock-nvbandwidth-1MiB | 1 | device_to_host_memcpy_ce | Passed | 0 | 0 | 7.17 | — | — |
| Stock 256M | stock-nvbandwidth-1MiB | 1 | device_to_host_memcpy_ce | Passed | 0 | 1 | 7.17 | — | — |
| Stock 256M | stock-nvbandwidth-1MiB | 1 | device_to_device_memcpy_read_ce | Waived | — | — | — | — | — |
| Stock 256M | stock-nvbandwidth-1MiB | 1 | device_to_device_memcpy_write_ce | Waived | — | — | — | — | — |
| Stock 256M | stock-nvbandwidth-256MiB | 256 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.38 | — | — |
| Stock 256M | stock-nvbandwidth-256MiB | 256 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.74 | — | — |
| Stock 256M | stock-nvbandwidth-256MiB | 256 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.68 | — | — |
| Stock 256M | stock-nvbandwidth-256MiB | 256 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.79 | — | — |
| Stock 256M | stock-nvbandwidth-256MiB | 256 | device_to_device_memcpy_read_ce | Waived | — | — | — | — | — |
| Stock 256M | stock-nvbandwidth-256MiB | 256 | device_to_device_memcpy_write_ce | Waived | — | — | — | — | — |
| B7 256M | nvbandwidth-16MiB | 16 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.82 | — | — |
| B7 256M | nvbandwidth-16MiB | 16 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.52 | — | — |
| B7 256M | nvbandwidth-16MiB | 16 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.93 | — | — |
| B7 256M | nvbandwidth-16MiB | 16 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.58 | — | — |
| B7 256M | nvbandwidth-16MiB | 16 | device_to_device_memcpy_read_ce | Passed | 0 | 1 | 5.20 | — | — |
| B7 256M | nvbandwidth-16MiB | 16 | device_to_device_memcpy_read_ce | Passed | 1 | 0 | 5.20 | — | — |
| B7 256M | nvbandwidth-16MiB | 16 | device_to_device_memcpy_write_ce | Passed | 0 | 1 | 5.22 | — | — |
| B7 256M | nvbandwidth-16MiB | 16 | device_to_device_memcpy_write_ce | Passed | 1 | 0 | 5.23 | — | — |
| B7 256M | nvbandwidth-1MiB | 1 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.60 | — | — |
| B7 256M | nvbandwidth-1MiB | 1 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.48 | — | — |
| B7 256M | nvbandwidth-1MiB | 1 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.95 | — | — |
| B7 256M | nvbandwidth-1MiB | 1 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.65 | — | — |
| B7 256M | nvbandwidth-1MiB | 1 | device_to_device_memcpy_read_ce | Passed | 0 | 1 | 4.92 | — | — |
| B7 256M | nvbandwidth-1MiB | 1 | device_to_device_memcpy_read_ce | Passed | 1 | 0 | 4.93 | — | — |
| B7 256M | nvbandwidth-1MiB | 1 | device_to_device_memcpy_write_ce | Passed | 0 | 1 | 5.18 | — | — |
| B7 256M | nvbandwidth-1MiB | 1 | device_to_device_memcpy_write_ce | Passed | 1 | 0 | 5.16 | — | — |
| B7 256M | nvbandwidth-256MiB | 256 | process | error | — | — | — | — | [CUDA_ERROR_NOT_SUPPORTED] operation not supported in expression res in bool DeviceBuffer::enablePeerAcess(const DeviceBuffer&)() : ./memcpy.cpp:291  |
| B7 256M | nvbandwidth-256MiB | 256 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.29 | — | — |
| B7 256M | nvbandwidth-256MiB | 256 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.60 | — | — |
| B7 256M | nvbandwidth-256MiB | 256 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.71 | — | — |
| B7 256M | nvbandwidth-256MiB | 256 | device_to_host_memcpy_ce | Passed | 0 | 1 | 7.09 | — | — |
| B7 256M | nvbandwidth-256MiB | 256 | device_to_device_memcpy_read_ce | Running | — | — | — | — | — |
| B7 256M | sweep/nvbandwidth-128MiB | 128 | process | error | — | — | — | 1 | [CUDA_ERROR_NOT_SUPPORTED] operation not supported in expression res in bool DeviceBuffer::enablePeerAcess(const DeviceBuffer&)() : ./memcpy.cpp:291  |
| B7 256M | sweep/nvbandwidth-128MiB | 128 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.37 | 1 | — |
| B7 256M | sweep/nvbandwidth-128MiB | 128 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.82 | 1 | — |
| B7 256M | sweep/nvbandwidth-128MiB | 128 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.90 | 1 | — |
| B7 256M | sweep/nvbandwidth-128MiB | 128 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.72 | 1 | — |
| B7 256M | sweep/nvbandwidth-128MiB | 128 | device_to_device_memcpy_read_ce | Running | — | — | — | 1 | — |
| B7 256M | sweep/nvbandwidth-128MiB-write | 128 | process | error | — | — | — | 1 | [CUDA_ERROR_NOT_SUPPORTED] operation not supported in expression res in bool DeviceBuffer::enablePeerAcess(const DeviceBuffer&)() : ./memcpy.cpp:291  |
| B7 256M | sweep/nvbandwidth-128MiB-write | 128 | device_to_device_memcpy_write_ce | Running | — | — | — | 1 | — |
| B7 256M | sweep/nvbandwidth-192MiB | 192 | process | error | — | — | — | 1 | [CUDA_ERROR_NOT_SUPPORTED] operation not supported in expression res in bool DeviceBuffer::enablePeerAcess(const DeviceBuffer&)() : ./memcpy.cpp:291  |
| B7 256M | sweep/nvbandwidth-192MiB | 192 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.55 | 1 | — |
| B7 256M | sweep/nvbandwidth-192MiB | 192 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.79 | 1 | — |
| B7 256M | sweep/nvbandwidth-192MiB | 192 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.88 | 1 | — |
| B7 256M | sweep/nvbandwidth-192MiB | 192 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.87 | 1 | — |
| B7 256M | sweep/nvbandwidth-192MiB | 192 | device_to_device_memcpy_read_ce | Running | — | — | — | 1 | — |
| B7 256M | sweep/nvbandwidth-192MiB-write | 192 | process | error | — | — | — | 1 | [CUDA_ERROR_NOT_SUPPORTED] operation not supported in expression res in bool DeviceBuffer::enablePeerAcess(const DeviceBuffer&)() : ./memcpy.cpp:291  |
| B7 256M | sweep/nvbandwidth-192MiB-write | 192 | device_to_device_memcpy_write_ce | Running | — | — | — | 1 | — |
| B7 256M | sweep/nvbandwidth-256MiB-read | 256 | process | error | — | — | — | 1 | [CUDA_ERROR_NOT_SUPPORTED] operation not supported in expression res in bool DeviceBuffer::enablePeerAcess(const DeviceBuffer&)() : ./memcpy.cpp:291  |
| B7 256M | sweep/nvbandwidth-256MiB-read | 256 | device_to_device_memcpy_read_ce | Running | — | — | — | 1 | — |
| B7 256M | sweep/nvbandwidth-256MiB-write | 256 | process | error | — | — | — | 1 | [CUDA_ERROR_NOT_SUPPORTED] operation not supported in expression res in bool DeviceBuffer::enablePeerAcess(const DeviceBuffer&)() : ./memcpy.cpp:291  |
| B7 256M | sweep/nvbandwidth-256MiB-write | 256 | device_to_device_memcpy_write_ce | Running | — | — | — | 1 | — |
| B7 256M | sweep/nvbandwidth-64MiB | 64 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.50 | 0 | — |
| B7 256M | sweep/nvbandwidth-64MiB | 64 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.89 | 0 | — |
| B7 256M | sweep/nvbandwidth-64MiB | 64 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.92 | 0 | — |
| B7 256M | sweep/nvbandwidth-64MiB | 64 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.74 | 0 | — |
| B7 256M | sweep/nvbandwidth-64MiB | 64 | device_to_device_memcpy_read_ce | Passed | 0 | 1 | 5.21 | 0 | — |
| B7 256M | sweep/nvbandwidth-64MiB | 64 | device_to_device_memcpy_read_ce | Passed | 1 | 0 | 5.21 | 0 | — |
| B7 256M | sweep/nvbandwidth-64MiB | 64 | device_to_device_memcpy_write_ce | Passed | 0 | 1 | 5.23 | 0 | — |
| B7 256M | sweep/nvbandwidth-64MiB | 64 | device_to_device_memcpy_write_ce | Passed | 1 | 0 | 5.23 | 0 | — |
| B8 256M off | nvbandwidth-16MiB | 16 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.39 | 0 | — |
| B8 256M off | nvbandwidth-16MiB | 16 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.87 | 0 | — |
| B8 256M off | nvbandwidth-16MiB | 16 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.68 | 0 | — |
| B8 256M off | nvbandwidth-16MiB | 16 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.67 | 0 | — |
| B8 256M off | nvbandwidth-16MiB | 16 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| B8 256M off | nvbandwidth-16MiB | 16 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| B8 256M off | nvbandwidth-1MiB | 1 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.50 | 0 | — |
| B8 256M off | nvbandwidth-1MiB | 1 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.70 | 0 | — |
| B8 256M off | nvbandwidth-1MiB | 1 | device_to_host_memcpy_ce | Passed | 0 | 0 | 7.02 | 0 | — |
| B8 256M off | nvbandwidth-1MiB | 1 | device_to_host_memcpy_ce | Passed | 0 | 1 | 7.05 | 0 | — |
| B8 256M off | nvbandwidth-1MiB | 1 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| B8 256M off | nvbandwidth-1MiB | 1 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| B8 256M off | nvbandwidth-256MiB | 256 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.37 | 0 | — |
| B8 256M off | nvbandwidth-256MiB | 256 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.82 | 0 | — |
| B8 256M off | nvbandwidth-256MiB | 256 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.85 | 0 | — |
| B8 256M off | nvbandwidth-256MiB | 256 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.84 | 0 | — |
| B8 256M off | nvbandwidth-256MiB | 256 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| B8 256M off | nvbandwidth-256MiB | 256 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| B8 256M off | sweep/nvbandwidth-128MiB | 128 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.36 | 0 | — |
| B8 256M off | sweep/nvbandwidth-128MiB | 128 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.89 | 0 | — |
| B8 256M off | sweep/nvbandwidth-128MiB | 128 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.98 | 0 | — |
| B8 256M off | sweep/nvbandwidth-128MiB | 128 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.97 | 0 | — |
| B8 256M off | sweep/nvbandwidth-128MiB | 128 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| B8 256M off | sweep/nvbandwidth-128MiB | 128 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| B8 256M off | sweep/nvbandwidth-192MiB | 192 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.47 | 0 | — |
| B8 256M off | sweep/nvbandwidth-192MiB | 192 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.79 | 0 | — |
| B8 256M off | sweep/nvbandwidth-192MiB | 192 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.96 | 0 | — |
| B8 256M off | sweep/nvbandwidth-192MiB | 192 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.98 | 0 | — |
| B8 256M off | sweep/nvbandwidth-192MiB | 192 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| B8 256M off | sweep/nvbandwidth-192MiB | 192 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| B8 256M off | sweep/nvbandwidth-256MiB-read | 256 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| B8 256M off | sweep/nvbandwidth-256MiB-write | 256 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| B8 256M off | sweep/nvbandwidth-64MiB | 64 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.46 | 0 | — |
| B8 256M off | sweep/nvbandwidth-64MiB | 64 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.89 | 0 | — |
| B8 256M off | sweep/nvbandwidth-64MiB | 64 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.88 | 0 | — |
| B8 256M off | sweep/nvbandwidth-64MiB | 64 | device_to_host_memcpy_ce | Passed | 0 | 1 | 7.09 | 0 | — |
| B8 256M off | sweep/nvbandwidth-64MiB | 64 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| B8 256M off | sweep/nvbandwidth-64MiB | 64 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| B8 256M on | nvbandwidth-16MiB | 16 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.31 | 0 | — |
| B8 256M on | nvbandwidth-16MiB | 16 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.85 | 0 | — |
| B8 256M on | nvbandwidth-16MiB | 16 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.94 | 0 | — |
| B8 256M on | nvbandwidth-16MiB | 16 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.82 | 0 | — |
| B8 256M on | nvbandwidth-16MiB | 16 | device_to_device_memcpy_read_ce | Passed | 0 | 1 | 5.21 | 0 | — |
| B8 256M on | nvbandwidth-16MiB | 16 | device_to_device_memcpy_read_ce | Passed | 1 | 0 | 5.20 | 0 | — |
| B8 256M on | nvbandwidth-16MiB | 16 | device_to_device_memcpy_write_ce | Passed | 0 | 1 | 5.22 | 0 | — |
| B8 256M on | nvbandwidth-16MiB | 16 | device_to_device_memcpy_write_ce | Passed | 1 | 0 | 5.23 | 0 | — |
| B8 256M on | nvbandwidth-1MiB | 1 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.76 | 0 | — |
| B8 256M on | nvbandwidth-1MiB | 1 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.74 | 0 | — |
| B8 256M on | nvbandwidth-1MiB | 1 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.91 | 0 | — |
| B8 256M on | nvbandwidth-1MiB | 1 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.94 | 0 | — |
| B8 256M on | nvbandwidth-1MiB | 1 | device_to_device_memcpy_read_ce | Passed | 0 | 1 | 4.91 | 0 | — |
| B8 256M on | nvbandwidth-1MiB | 1 | device_to_device_memcpy_read_ce | Passed | 1 | 0 | 4.93 | 0 | — |
| B8 256M on | nvbandwidth-1MiB | 1 | device_to_device_memcpy_write_ce | Passed | 0 | 1 | 5.16 | 0 | — |
| B8 256M on | nvbandwidth-1MiB | 1 | device_to_device_memcpy_write_ce | Passed | 1 | 0 | 5.17 | 0 | — |
| B8 256M on | nvbandwidth-256MiB | 256 | process | error | — | — | — | 1 | [CUDA_ERROR_NOT_SUPPORTED] operation not supported in expression res in bool DeviceBuffer::enablePeerAcess(const DeviceBuffer&)() : ./memcpy.cpp:291  |
| B8 256M on | nvbandwidth-256MiB | 256 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.53 | 1 | — |
| B8 256M on | nvbandwidth-256MiB | 256 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.80 | 1 | — |
| B8 256M on | nvbandwidth-256MiB | 256 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.69 | 1 | — |
| B8 256M on | nvbandwidth-256MiB | 256 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.72 | 1 | — |
| B8 256M on | nvbandwidth-256MiB | 256 | device_to_device_memcpy_read_ce | Running | — | — | — | 1 | — |
| B8 256M on | nvbandwidth-256MiB-write | 256 | process | error | — | — | — | 1 | [CUDA_ERROR_NOT_SUPPORTED] operation not supported in expression res in bool DeviceBuffer::enablePeerAcess(const DeviceBuffer&)() : ./memcpy.cpp:291  |
| B8 256M on | nvbandwidth-256MiB-write | 256 | device_to_device_memcpy_write_ce | Running | — | — | — | 1 | — |
| B8 256M on | sweep/nvbandwidth-128MiB | 128 | process | error | — | — | — | 1 | [CUDA_ERROR_NOT_SUPPORTED] operation not supported in expression res in bool DeviceBuffer::enablePeerAcess(const DeviceBuffer&)() : ./memcpy.cpp:291  |
| B8 256M on | sweep/nvbandwidth-128MiB | 128 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.52 | 1 | — |
| B8 256M on | sweep/nvbandwidth-128MiB | 128 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.82 | 1 | — |
| B8 256M on | sweep/nvbandwidth-128MiB | 128 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.79 | 1 | — |
| B8 256M on | sweep/nvbandwidth-128MiB | 128 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.92 | 1 | — |
| B8 256M on | sweep/nvbandwidth-128MiB | 128 | device_to_device_memcpy_read_ce | Running | — | — | — | 1 | — |
| B8 256M on | sweep/nvbandwidth-128MiB-write | 128 | process | error | — | — | — | 1 | [CUDA_ERROR_NOT_SUPPORTED] operation not supported in expression res in bool DeviceBuffer::enablePeerAcess(const DeviceBuffer&)() : ./memcpy.cpp:291  |
| B8 256M on | sweep/nvbandwidth-128MiB-write | 128 | device_to_device_memcpy_write_ce | Running | — | — | — | 1 | — |
| B8 256M on | sweep/nvbandwidth-192MiB | 192 | process | error | — | — | — | 1 | [CUDA_ERROR_NOT_SUPPORTED] operation not supported in expression res in bool DeviceBuffer::enablePeerAcess(const DeviceBuffer&)() : ./memcpy.cpp:291  |
| B8 256M on | sweep/nvbandwidth-192MiB | 192 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.34 | 1 | — |
| B8 256M on | sweep/nvbandwidth-192MiB | 192 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.85 | 1 | — |
| B8 256M on | sweep/nvbandwidth-192MiB | 192 | device_to_host_memcpy_ce | Passed | 0 | 0 | 7.01 | 1 | — |
| B8 256M on | sweep/nvbandwidth-192MiB | 192 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.89 | 1 | — |
| B8 256M on | sweep/nvbandwidth-192MiB | 192 | device_to_device_memcpy_read_ce | Running | — | — | — | 1 | — |
| B8 256M on | sweep/nvbandwidth-192MiB-write | 192 | process | error | — | — | — | 1 | [CUDA_ERROR_NOT_SUPPORTED] operation not supported in expression res in bool DeviceBuffer::enablePeerAcess(const DeviceBuffer&)() : ./memcpy.cpp:291  |
| B8 256M on | sweep/nvbandwidth-192MiB-write | 192 | device_to_device_memcpy_write_ce | Running | — | — | — | 1 | — |
| B8 256M on | sweep/nvbandwidth-256MiB-read | 256 | process | error | — | — | — | 1 | [CUDA_ERROR_NOT_SUPPORTED] operation not supported in expression res in bool DeviceBuffer::enablePeerAcess(const DeviceBuffer&)() : ./memcpy.cpp:291  |
| B8 256M on | sweep/nvbandwidth-256MiB-read | 256 | device_to_device_memcpy_read_ce | Running | — | — | — | 1 | — |
| B8 256M on | sweep/nvbandwidth-256MiB-write | 256 | process | error | — | — | — | 1 | [CUDA_ERROR_NOT_SUPPORTED] operation not supported in expression res in bool DeviceBuffer::enablePeerAcess(const DeviceBuffer&)() : ./memcpy.cpp:291  |
| B8 256M on | sweep/nvbandwidth-256MiB-write | 256 | device_to_device_memcpy_write_ce | Running | — | — | — | 1 | — |
| B8 256M on | sweep/nvbandwidth-64MiB | 64 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.41 | 0 | — |
| B8 256M on | sweep/nvbandwidth-64MiB | 64 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.81 | 0 | — |
| B8 256M on | sweep/nvbandwidth-64MiB | 64 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.76 | 0 | — |
| B8 256M on | sweep/nvbandwidth-64MiB | 64 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.77 | 0 | — |
| B8 256M on | sweep/nvbandwidth-64MiB | 64 | device_to_device_memcpy_read_ce | Passed | 0 | 1 | 5.21 | 0 | — |
| B8 256M on | sweep/nvbandwidth-64MiB | 64 | device_to_device_memcpy_read_ce | Passed | 1 | 0 | 5.21 | 0 | — |
| B8 256M on | sweep/nvbandwidth-64MiB | 64 | device_to_device_memcpy_write_ce | Passed | 0 | 1 | 5.23 | 0 | — |
| B8 256M on | sweep/nvbandwidth-64MiB | 64 | device_to_device_memcpy_write_ce | Passed | 1 | 0 | 5.23 | 0 | — |
| B8 16G on | nvbandwidth-16MiB | 16 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.39 | 0 | — |
| B8 16G on | nvbandwidth-16MiB | 16 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.78 | 0 | — |
| B8 16G on | nvbandwidth-16MiB | 16 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.50 | 0 | — |
| B8 16G on | nvbandwidth-16MiB | 16 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.74 | 0 | — |
| B8 16G on | nvbandwidth-16MiB | 16 | device_to_device_memcpy_read_ce | Passed | 0 | 1 | 5.21 | 0 | — |
| B8 16G on | nvbandwidth-16MiB | 16 | device_to_device_memcpy_read_ce | Passed | 1 | 0 | 5.20 | 0 | — |
| B8 16G on | nvbandwidth-16MiB | 16 | device_to_device_memcpy_write_ce | Passed | 0 | 1 | 5.22 | 0 | — |
| B8 16G on | nvbandwidth-16MiB | 16 | device_to_device_memcpy_write_ce | Passed | 1 | 0 | 5.23 | 0 | — |
| B8 16G on | nvbandwidth-1MiB | 1 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.33 | 0 | — |
| B8 16G on | nvbandwidth-1MiB | 1 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.55 | 0 | — |
| B8 16G on | nvbandwidth-1MiB | 1 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.41 | 0 | — |
| B8 16G on | nvbandwidth-1MiB | 1 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.27 | 0 | — |
| B8 16G on | nvbandwidth-1MiB | 1 | device_to_device_memcpy_read_ce | Passed | 0 | 1 | 4.93 | 0 | — |
| B8 16G on | nvbandwidth-1MiB | 1 | device_to_device_memcpy_read_ce | Passed | 1 | 0 | 4.93 | 0 | — |
| B8 16G on | nvbandwidth-1MiB | 1 | device_to_device_memcpy_write_ce | Passed | 0 | 1 | 5.17 | 0 | — |
| B8 16G on | nvbandwidth-1MiB | 1 | device_to_device_memcpy_write_ce | Passed | 1 | 0 | 5.17 | 0 | — |
| B8 16G on | nvbandwidth-256MiB | 256 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.29 | 0 | — |
| B8 16G on | nvbandwidth-256MiB | 256 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.75 | 0 | — |
| B8 16G on | nvbandwidth-256MiB | 256 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.81 | 0 | — |
| B8 16G on | nvbandwidth-256MiB | 256 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.77 | 0 | — |
| B8 16G on | nvbandwidth-256MiB | 256 | device_to_device_memcpy_read_ce | Passed | 0 | 1 | 5.21 | 0 | — |
| B8 16G on | nvbandwidth-256MiB | 256 | device_to_device_memcpy_read_ce | Passed | 1 | 0 | 5.21 | 0 | — |
| B8 16G on | nvbandwidth-256MiB | 256 | device_to_device_memcpy_write_ce | Passed | 0 | 1 | 5.23 | 0 | — |
| B8 16G on | nvbandwidth-256MiB | 256 | device_to_device_memcpy_write_ce | Passed | 1 | 0 | 5.23 | 0 | — |
| B8 16G on | sweep/nvbandwidth-1024MiB | 1024 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.43 | 0 | — |
| B8 16G on | sweep/nvbandwidth-1024MiB | 1024 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.89 | 0 | — |
| B8 16G on | sweep/nvbandwidth-1024MiB | 1024 | device_to_host_memcpy_ce | Passed | 0 | 0 | 7.05 | 0 | — |
| B8 16G on | sweep/nvbandwidth-1024MiB | 1024 | device_to_host_memcpy_ce | Passed | 0 | 1 | 7.04 | 0 | — |
| B8 16G on | sweep/nvbandwidth-1024MiB | 1024 | device_to_device_memcpy_read_ce | Passed | 0 | 1 | 5.21 | 0 | — |
| B8 16G on | sweep/nvbandwidth-1024MiB | 1024 | device_to_device_memcpy_read_ce | Passed | 1 | 0 | 5.21 | 0 | — |
| B8 16G on | sweep/nvbandwidth-1024MiB | 1024 | device_to_device_memcpy_write_ce | Passed | 0 | 1 | 5.23 | 0 | — |
| B8 16G on | sweep/nvbandwidth-1024MiB | 1024 | device_to_device_memcpy_write_ce | Passed | 1 | 0 | 5.23 | 0 | — |
| B8 16G on | sweep/nvbandwidth-128MiB | 128 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.45 | 0 | — |
| B8 16G on | sweep/nvbandwidth-128MiB | 128 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.68 | 0 | — |
| B8 16G on | sweep/nvbandwidth-128MiB | 128 | device_to_host_memcpy_ce | Passed | 0 | 0 | 7.09 | 0 | — |
| B8 16G on | sweep/nvbandwidth-128MiB | 128 | device_to_host_memcpy_ce | Passed | 0 | 1 | 7.04 | 0 | — |
| B8 16G on | sweep/nvbandwidth-128MiB | 128 | device_to_device_memcpy_read_ce | Passed | 0 | 1 | 5.21 | 0 | — |
| B8 16G on | sweep/nvbandwidth-128MiB | 128 | device_to_device_memcpy_read_ce | Passed | 1 | 0 | 5.21 | 0 | — |
| B8 16G on | sweep/nvbandwidth-128MiB | 128 | device_to_device_memcpy_write_ce | Passed | 0 | 1 | 5.23 | 0 | — |
| B8 16G on | sweep/nvbandwidth-128MiB | 128 | device_to_device_memcpy_write_ce | Passed | 1 | 0 | 5.23 | 0 | — |
| B8 16G on | sweep/nvbandwidth-192MiB | 192 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.64 | 0 | — |
| B8 16G on | sweep/nvbandwidth-192MiB | 192 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.90 | 0 | — |
| B8 16G on | sweep/nvbandwidth-192MiB | 192 | device_to_host_memcpy_ce | Passed | 0 | 0 | 7.04 | 0 | — |
| B8 16G on | sweep/nvbandwidth-192MiB | 192 | device_to_host_memcpy_ce | Passed | 0 | 1 | 7.02 | 0 | — |
| B8 16G on | sweep/nvbandwidth-192MiB | 192 | device_to_device_memcpy_read_ce | Passed | 0 | 1 | 5.21 | 0 | — |
| B8 16G on | sweep/nvbandwidth-192MiB | 192 | device_to_device_memcpy_read_ce | Passed | 1 | 0 | 5.21 | 0 | — |
| B8 16G on | sweep/nvbandwidth-192MiB | 192 | device_to_device_memcpy_write_ce | Passed | 0 | 1 | 5.23 | 0 | — |
| B8 16G on | sweep/nvbandwidth-192MiB | 192 | device_to_device_memcpy_write_ce | Passed | 1 | 0 | 5.23 | 0 | — |
| B8 16G on | sweep/nvbandwidth-256MiB-read | 256 | device_to_device_memcpy_read_ce | Passed | 0 | 1 | 5.21 | 0 | — |
| B8 16G on | sweep/nvbandwidth-256MiB-read | 256 | device_to_device_memcpy_read_ce | Passed | 1 | 0 | 5.21 | 0 | — |
| B8 16G on | sweep/nvbandwidth-256MiB-write | 256 | device_to_device_memcpy_write_ce | Passed | 0 | 1 | 5.23 | 0 | — |
| B8 16G on | sweep/nvbandwidth-256MiB-write | 256 | device_to_device_memcpy_write_ce | Passed | 1 | 0 | 5.23 | 0 | — |
| B8 16G on | sweep/nvbandwidth-64MiB | 64 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.44 | 0 | — |
| B8 16G on | sweep/nvbandwidth-64MiB | 64 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.85 | 0 | — |
| B8 16G on | sweep/nvbandwidth-64MiB | 64 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.71 | 0 | — |
| B8 16G on | sweep/nvbandwidth-64MiB | 64 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.93 | 0 | — |
| B8 16G on | sweep/nvbandwidth-64MiB | 64 | device_to_device_memcpy_read_ce | Passed | 0 | 1 | 5.21 | 0 | — |
| B8 16G on | sweep/nvbandwidth-64MiB | 64 | device_to_device_memcpy_read_ce | Passed | 1 | 0 | 5.21 | 0 | — |
| B8 16G on | sweep/nvbandwidth-64MiB | 64 | device_to_device_memcpy_write_ce | Passed | 0 | 1 | 5.23 | 0 | — |
| B8 16G on | sweep/nvbandwidth-64MiB | 64 | device_to_device_memcpy_write_ce | Passed | 1 | 0 | 5.23 | 0 | — |
| B8 16G off | nvbandwidth-16MiB | 16 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.37 | 0 | — |
| B8 16G off | nvbandwidth-16MiB | 16 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.78 | 0 | — |
| B8 16G off | nvbandwidth-16MiB | 16 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.67 | 0 | — |
| B8 16G off | nvbandwidth-16MiB | 16 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.77 | 0 | — |
| B8 16G off | nvbandwidth-16MiB | 16 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| B8 16G off | nvbandwidth-16MiB | 16 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| B8 16G off | nvbandwidth-1MiB | 1 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.34 | 0 | — |
| B8 16G off | nvbandwidth-1MiB | 1 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.68 | 0 | — |
| B8 16G off | nvbandwidth-1MiB | 1 | device_to_host_memcpy_ce | Passed | 0 | 0 | 7.00 | 0 | — |
| B8 16G off | nvbandwidth-1MiB | 1 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.96 | 0 | — |
| B8 16G off | nvbandwidth-1MiB | 1 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| B8 16G off | nvbandwidth-1MiB | 1 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| B8 16G off | nvbandwidth-256MiB | 256 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.34 | 0 | — |
| B8 16G off | nvbandwidth-256MiB | 256 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.78 | 0 | — |
| B8 16G off | nvbandwidth-256MiB | 256 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.76 | 0 | — |
| B8 16G off | nvbandwidth-256MiB | 256 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.79 | 0 | — |
| B8 16G off | nvbandwidth-256MiB | 256 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| B8 16G off | nvbandwidth-256MiB | 256 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| B8 16G off | sweep/nvbandwidth-1024MiB | 1024 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.61 | 0 | — |
| B8 16G off | sweep/nvbandwidth-1024MiB | 1024 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.84 | 0 | — |
| B8 16G off | sweep/nvbandwidth-1024MiB | 1024 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.96 | 0 | — |
| B8 16G off | sweep/nvbandwidth-1024MiB | 1024 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.97 | 0 | — |
| B8 16G off | sweep/nvbandwidth-1024MiB | 1024 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| B8 16G off | sweep/nvbandwidth-1024MiB | 1024 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| B8 16G off | sweep/nvbandwidth-128MiB | 128 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.41 | 0 | — |
| B8 16G off | sweep/nvbandwidth-128MiB | 128 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.88 | 0 | — |
| B8 16G off | sweep/nvbandwidth-128MiB | 128 | device_to_host_memcpy_ce | Passed | 0 | 0 | 7.00 | 0 | — |
| B8 16G off | sweep/nvbandwidth-128MiB | 128 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.74 | 0 | — |
| B8 16G off | sweep/nvbandwidth-128MiB | 128 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| B8 16G off | sweep/nvbandwidth-128MiB | 128 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| B8 16G off | sweep/nvbandwidth-192MiB | 192 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.62 | 0 | — |
| B8 16G off | sweep/nvbandwidth-192MiB | 192 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.89 | 0 | — |
| B8 16G off | sweep/nvbandwidth-192MiB | 192 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.95 | 0 | — |
| B8 16G off | sweep/nvbandwidth-192MiB | 192 | device_to_host_memcpy_ce | Passed | 0 | 1 | 7.00 | 0 | — |
| B8 16G off | sweep/nvbandwidth-192MiB | 192 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| B8 16G off | sweep/nvbandwidth-192MiB | 192 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| B8 16G off | sweep/nvbandwidth-256MiB-read | 256 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| B8 16G off | sweep/nvbandwidth-256MiB-write | 256 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| B8 16G off | sweep/nvbandwidth-64MiB | 64 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.31 | 0 | — |
| B8 16G off | sweep/nvbandwidth-64MiB | 64 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.83 | 0 | — |
| B8 16G off | sweep/nvbandwidth-64MiB | 64 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.97 | 0 | — |
| B8 16G off | sweep/nvbandwidth-64MiB | 64 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.74 | 0 | — |
| B8 16G off | sweep/nvbandwidth-64MiB | 64 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| B8 16G off | sweep/nvbandwidth-64MiB | 64 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| PR294 16G on | nvbandwidth-16MiB | 16 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.55 | 0 | — |
| PR294 16G on | nvbandwidth-16MiB | 16 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.71 | 0 | — |
| PR294 16G on | nvbandwidth-16MiB | 16 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.44 | 0 | — |
| PR294 16G on | nvbandwidth-16MiB | 16 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.67 | 0 | — |
| PR294 16G on | nvbandwidth-16MiB | 16 | device_to_device_memcpy_read_ce | Passed | 0 | 1 | 5.21 | 0 | — |
| PR294 16G on | nvbandwidth-16MiB | 16 | device_to_device_memcpy_read_ce | Passed | 1 | 0 | 5.20 | 0 | — |
| PR294 16G on | nvbandwidth-16MiB | 16 | device_to_device_memcpy_write_ce | Passed | 0 | 1 | 5.22 | 0 | — |
| PR294 16G on | nvbandwidth-16MiB | 16 | device_to_device_memcpy_write_ce | Passed | 1 | 0 | 5.23 | 0 | — |
| PR294 16G on | nvbandwidth-1MiB | 1 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.67 | 0 | — |
| PR294 16G on | nvbandwidth-1MiB | 1 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.62 | 0 | — |
| PR294 16G on | nvbandwidth-1MiB | 1 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.94 | 0 | — |
| PR294 16G on | nvbandwidth-1MiB | 1 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.84 | 0 | — |
| PR294 16G on | nvbandwidth-1MiB | 1 | device_to_device_memcpy_read_ce | Passed | 0 | 1 | 4.93 | 0 | — |
| PR294 16G on | nvbandwidth-1MiB | 1 | device_to_device_memcpy_read_ce | Passed | 1 | 0 | 4.93 | 0 | — |
| PR294 16G on | nvbandwidth-1MiB | 1 | device_to_device_memcpy_write_ce | Passed | 0 | 1 | 5.17 | 0 | — |
| PR294 16G on | nvbandwidth-1MiB | 1 | device_to_device_memcpy_write_ce | Passed | 1 | 0 | 5.17 | 0 | — |
| PR294 16G on | nvbandwidth-256MiB | 256 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.22 | 0 | — |
| PR294 16G on | nvbandwidth-256MiB | 256 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.59 | 0 | — |
| PR294 16G on | nvbandwidth-256MiB | 256 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.66 | 0 | — |
| PR294 16G on | nvbandwidth-256MiB | 256 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.74 | 0 | — |
| PR294 16G on | nvbandwidth-256MiB | 256 | device_to_device_memcpy_read_ce | Passed | 0 | 1 | 5.21 | 0 | — |
| PR294 16G on | nvbandwidth-256MiB | 256 | device_to_device_memcpy_read_ce | Passed | 1 | 0 | 5.21 | 0 | — |
| PR294 16G on | nvbandwidth-256MiB | 256 | device_to_device_memcpy_write_ce | Passed | 0 | 1 | 5.23 | 0 | — |
| PR294 16G on | nvbandwidth-256MiB | 256 | device_to_device_memcpy_write_ce | Passed | 1 | 0 | 5.23 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-1024MiB | 1024 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.52 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-1024MiB | 1024 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.78 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-1024MiB | 1024 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.80 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-1024MiB | 1024 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.86 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-1024MiB | 1024 | device_to_device_memcpy_read_ce | Passed | 0 | 1 | 5.21 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-1024MiB | 1024 | device_to_device_memcpy_read_ce | Passed | 1 | 0 | 5.21 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-1024MiB | 1024 | device_to_device_memcpy_write_ce | Passed | 0 | 1 | 5.23 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-1024MiB | 1024 | device_to_device_memcpy_write_ce | Passed | 1 | 0 | 5.23 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-128MiB | 128 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.30 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-128MiB | 128 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.75 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-128MiB | 128 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.67 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-128MiB | 128 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.85 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-128MiB | 128 | device_to_device_memcpy_read_ce | Passed | 0 | 1 | 5.21 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-128MiB | 128 | device_to_device_memcpy_read_ce | Passed | 1 | 0 | 5.21 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-128MiB | 128 | device_to_device_memcpy_write_ce | Passed | 0 | 1 | 5.23 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-128MiB | 128 | device_to_device_memcpy_write_ce | Passed | 1 | 0 | 5.23 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-192MiB | 192 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.36 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-192MiB | 192 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.76 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-192MiB | 192 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.82 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-192MiB | 192 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.77 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-192MiB | 192 | device_to_device_memcpy_read_ce | Passed | 0 | 1 | 5.21 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-192MiB | 192 | device_to_device_memcpy_read_ce | Passed | 1 | 0 | 5.21 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-192MiB | 192 | device_to_device_memcpy_write_ce | Passed | 0 | 1 | 5.23 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-192MiB | 192 | device_to_device_memcpy_write_ce | Passed | 1 | 0 | 5.23 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-256MiB-read | 256 | device_to_device_memcpy_read_ce | Passed | 0 | 1 | 5.21 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-256MiB-read | 256 | device_to_device_memcpy_read_ce | Passed | 1 | 0 | 5.21 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-256MiB-write | 256 | device_to_device_memcpy_write_ce | Passed | 0 | 1 | 5.23 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-256MiB-write | 256 | device_to_device_memcpy_write_ce | Passed | 1 | 0 | 5.23 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-64MiB | 64 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.50 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-64MiB | 64 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.80 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-64MiB | 64 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.81 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-64MiB | 64 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.84 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-64MiB | 64 | device_to_device_memcpy_read_ce | Passed | 0 | 1 | 5.21 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-64MiB | 64 | device_to_device_memcpy_read_ce | Passed | 1 | 0 | 5.21 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-64MiB | 64 | device_to_device_memcpy_write_ce | Passed | 0 | 1 | 5.23 | 0 | — |
| PR294 16G on | sweep/nvbandwidth-64MiB | 64 | device_to_device_memcpy_write_ce | Passed | 1 | 0 | 5.23 | 0 | — |
| PR294 16G off | nvbandwidth-16MiB | 16 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.40 | 0 | — |
| PR294 16G off | nvbandwidth-16MiB | 16 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.81 | 0 | — |
| PR294 16G off | nvbandwidth-16MiB | 16 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.70 | 0 | — |
| PR294 16G off | nvbandwidth-16MiB | 16 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.83 | 0 | — |
| PR294 16G off | nvbandwidth-16MiB | 16 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| PR294 16G off | nvbandwidth-16MiB | 16 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| PR294 16G off | nvbandwidth-1MiB | 1 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.81 | 0 | — |
| PR294 16G off | nvbandwidth-1MiB | 1 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.72 | 0 | — |
| PR294 16G off | nvbandwidth-1MiB | 1 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.80 | 0 | — |
| PR294 16G off | nvbandwidth-1MiB | 1 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.83 | 0 | — |
| PR294 16G off | nvbandwidth-1MiB | 1 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| PR294 16G off | nvbandwidth-1MiB | 1 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| PR294 16G off | nvbandwidth-256MiB | 256 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.47 | 0 | — |
| PR294 16G off | nvbandwidth-256MiB | 256 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.87 | 0 | — |
| PR294 16G off | nvbandwidth-256MiB | 256 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.93 | 0 | — |
| PR294 16G off | nvbandwidth-256MiB | 256 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.96 | 0 | — |
| PR294 16G off | nvbandwidth-256MiB | 256 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| PR294 16G off | nvbandwidth-256MiB | 256 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| PR294 16G off | sweep/nvbandwidth-1024MiB | 1024 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.55 | 0 | — |
| PR294 16G off | sweep/nvbandwidth-1024MiB | 1024 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.84 | 0 | — |
| PR294 16G off | sweep/nvbandwidth-1024MiB | 1024 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.83 | 0 | — |
| PR294 16G off | sweep/nvbandwidth-1024MiB | 1024 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.88 | 0 | — |
| PR294 16G off | sweep/nvbandwidth-1024MiB | 1024 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| PR294 16G off | sweep/nvbandwidth-1024MiB | 1024 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| PR294 16G off | sweep/nvbandwidth-128MiB | 128 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.43 | 0 | — |
| PR294 16G off | sweep/nvbandwidth-128MiB | 128 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.75 | 0 | — |
| PR294 16G off | sweep/nvbandwidth-128MiB | 128 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.84 | 0 | — |
| PR294 16G off | sweep/nvbandwidth-128MiB | 128 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.88 | 0 | — |
| PR294 16G off | sweep/nvbandwidth-128MiB | 128 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| PR294 16G off | sweep/nvbandwidth-128MiB | 128 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| PR294 16G off | sweep/nvbandwidth-192MiB | 192 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.28 | 0 | — |
| PR294 16G off | sweep/nvbandwidth-192MiB | 192 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.83 | 0 | — |
| PR294 16G off | sweep/nvbandwidth-192MiB | 192 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.87 | 0 | — |
| PR294 16G off | sweep/nvbandwidth-192MiB | 192 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.93 | 0 | — |
| PR294 16G off | sweep/nvbandwidth-192MiB | 192 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| PR294 16G off | sweep/nvbandwidth-192MiB | 192 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| PR294 16G off | sweep/nvbandwidth-256MiB-read | 256 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| PR294 16G off | sweep/nvbandwidth-256MiB-write | 256 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| PR294 16G off | sweep/nvbandwidth-64MiB | 64 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.44 | 0 | — |
| PR294 16G off | sweep/nvbandwidth-64MiB | 64 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.90 | 0 | — |
| PR294 16G off | sweep/nvbandwidth-64MiB | 64 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.95 | 0 | — |
| PR294 16G off | sweep/nvbandwidth-64MiB | 64 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.87 | 0 | — |
| PR294 16G off | sweep/nvbandwidth-64MiB | 64 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| PR294 16G off | sweep/nvbandwidth-64MiB | 64 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| Stock 16G | nvbandwidth-1024MiB | 1024 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.38 | 0 | — |
| Stock 16G | nvbandwidth-1024MiB | 1024 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.83 | 0 | — |
| Stock 16G | nvbandwidth-1024MiB | 1024 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.77 | 0 | — |
| Stock 16G | nvbandwidth-1024MiB | 1024 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.84 | 0 | — |
| Stock 16G | nvbandwidth-1024MiB | 1024 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| Stock 16G | nvbandwidth-1024MiB | 1024 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| Stock 16G | nvbandwidth-128MiB | 128 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.57 | 0 | — |
| Stock 16G | nvbandwidth-128MiB | 128 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.90 | 0 | — |
| Stock 16G | nvbandwidth-128MiB | 128 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.80 | 0 | — |
| Stock 16G | nvbandwidth-128MiB | 128 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.86 | 0 | — |
| Stock 16G | nvbandwidth-128MiB | 128 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| Stock 16G | nvbandwidth-128MiB | 128 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| Stock 16G | nvbandwidth-16MiB | 16 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.49 | 0 | — |
| Stock 16G | nvbandwidth-16MiB | 16 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.89 | 0 | — |
| Stock 16G | nvbandwidth-16MiB | 16 | device_to_host_memcpy_ce | Passed | 0 | 0 | 7.02 | 0 | — |
| Stock 16G | nvbandwidth-16MiB | 16 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.98 | 0 | — |
| Stock 16G | nvbandwidth-16MiB | 16 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| Stock 16G | nvbandwidth-16MiB | 16 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| Stock 16G | nvbandwidth-192MiB | 192 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.58 | 0 | — |
| Stock 16G | nvbandwidth-192MiB | 192 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.80 | 0 | — |
| Stock 16G | nvbandwidth-192MiB | 192 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.89 | 0 | — |
| Stock 16G | nvbandwidth-192MiB | 192 | device_to_host_memcpy_ce | Passed | 0 | 1 | 7.03 | 0 | — |
| Stock 16G | nvbandwidth-192MiB | 192 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| Stock 16G | nvbandwidth-192MiB | 192 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| Stock 16G | nvbandwidth-1MiB | 1 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.82 | 0 | — |
| Stock 16G | nvbandwidth-1MiB | 1 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.83 | 0 | — |
| Stock 16G | nvbandwidth-1MiB | 1 | device_to_host_memcpy_ce | Passed | 0 | 0 | 7.11 | 0 | — |
| Stock 16G | nvbandwidth-1MiB | 1 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.96 | 0 | — |
| Stock 16G | nvbandwidth-1MiB | 1 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| Stock 16G | nvbandwidth-1MiB | 1 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| Stock 16G | nvbandwidth-256MiB | 256 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.56 | 0 | — |
| Stock 16G | nvbandwidth-256MiB | 256 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.86 | 0 | — |
| Stock 16G | nvbandwidth-256MiB | 256 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.88 | 0 | — |
| Stock 16G | nvbandwidth-256MiB | 256 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.91 | 0 | — |
| Stock 16G | nvbandwidth-256MiB | 256 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| Stock 16G | nvbandwidth-256MiB | 256 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| Stock 16G | nvbandwidth-64MiB | 64 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.55 | 0 | — |
| Stock 16G | nvbandwidth-64MiB | 64 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.89 | 0 | — |
| Stock 16G | nvbandwidth-64MiB | 64 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.68 | 0 | — |
| Stock 16G | nvbandwidth-64MiB | 64 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.80 | 0 | — |
| Stock 16G | nvbandwidth-64MiB | 64 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| Stock 16G | nvbandwidth-64MiB | 64 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| PR360 16G off | nvbandwidth-16MiB | 16 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.81 | 0 | — |
| PR360 16G off | nvbandwidth-16MiB | 16 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.88 | 0 | — |
| PR360 16G off | nvbandwidth-16MiB | 16 | device_to_host_memcpy_ce | Passed | 0 | 0 | 7.01 | 0 | — |
| PR360 16G off | nvbandwidth-16MiB | 16 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.89 | 0 | — |
| PR360 16G off | nvbandwidth-16MiB | 16 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| PR360 16G off | nvbandwidth-16MiB | 16 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| PR360 16G off | nvbandwidth-1MiB | 1 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.51 | 0 | — |
| PR360 16G off | nvbandwidth-1MiB | 1 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.68 | 0 | — |
| PR360 16G off | nvbandwidth-1MiB | 1 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.96 | 0 | — |
| PR360 16G off | nvbandwidth-1MiB | 1 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.99 | 0 | — |
| PR360 16G off | nvbandwidth-1MiB | 1 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| PR360 16G off | nvbandwidth-1MiB | 1 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| PR360 16G off | nvbandwidth-256MiB | 256 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.62 | 0 | — |
| PR360 16G off | nvbandwidth-256MiB | 256 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.79 | 0 | — |
| PR360 16G off | nvbandwidth-256MiB | 256 | device_to_host_memcpy_ce | Passed | 0 | 0 | 6.89 | 0 | — |
| PR360 16G off | nvbandwidth-256MiB | 256 | device_to_host_memcpy_ce | Passed | 0 | 1 | 6.74 | 0 | — |
| PR360 16G off | nvbandwidth-256MiB | 256 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| PR360 16G off | nvbandwidth-256MiB | 256 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| PR383 on PR294 16G off | nvbandwidth-16MiB | 16 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.85 | 0 | — |
| PR383 on PR294 16G off | nvbandwidth-16MiB | 16 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.92 | 0 | — |
| PR383 on PR294 16G off | nvbandwidth-16MiB | 16 | device_to_host_memcpy_ce | Passed | 0 | 0 | 7.13 | 0 | — |
| PR383 on PR294 16G off | nvbandwidth-16MiB | 16 | device_to_host_memcpy_ce | Passed | 0 | 1 | 7.15 | 0 | — |
| PR383 on PR294 16G off | nvbandwidth-16MiB | 16 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| PR383 on PR294 16G off | nvbandwidth-16MiB | 16 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| PR383 on PR294 16G off | nvbandwidth-1MiB | 1 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.84 | 0 | — |
| PR383 on PR294 16G off | nvbandwidth-1MiB | 1 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.78 | 0 | — |
| PR383 on PR294 16G off | nvbandwidth-1MiB | 1 | device_to_host_memcpy_ce | Passed | 0 | 0 | 7.03 | 0 | — |
| PR383 on PR294 16G off | nvbandwidth-1MiB | 1 | device_to_host_memcpy_ce | Passed | 0 | 1 | 7.02 | 0 | — |
| PR383 on PR294 16G off | nvbandwidth-1MiB | 1 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| PR383 on PR294 16G off | nvbandwidth-1MiB | 1 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |
| PR383 on PR294 16G off | nvbandwidth-256MiB | 256 | host_to_device_memcpy_ce | Passed | 0 | 0 | 6.63 | 0 | — |
| PR383 on PR294 16G off | nvbandwidth-256MiB | 256 | host_to_device_memcpy_ce | Passed | 0 | 1 | 6.92 | 0 | — |
| PR383 on PR294 16G off | nvbandwidth-256MiB | 256 | device_to_host_memcpy_ce | Passed | 0 | 0 | 7.04 | 0 | — |
| PR383 on PR294 16G off | nvbandwidth-256MiB | 256 | device_to_host_memcpy_ce | Passed | 0 | 1 | 7.03 | 0 | — |
| PR383 on PR294 16G off | nvbandwidth-256MiB | 256 | device_to_device_memcpy_read_ce | Waived | — | — | — | 0 | — |
| PR383 on PR294 16G off | nvbandwidth-256MiB | 256 | device_to_device_memcpy_write_ce | Waived | — | — | — | 0 | — |

## Peer checks

| Configuration | Run | Direction | CUDA can access | Verified bytes per operation | NVML read | NVML write |
| --- | --- | --- | --- | --- | --- | --- |
| Stock 256M | stock | 0->1 | 0 | — | NS | NS |
| Stock 256M | stock | 1->0 | 0 | — | NS | NS |
| B7 256M | nvdriver | 0->1 | 1 | 262144 | OK | OK |
| B7 256M | nvdriver | 1->0 | 1 | 262144 | OK | OK |
| B7 256M | stock before handoff | 0->1 | 0 | — | NS | NS |
| B7 256M | stock before handoff | 1->0 | 0 | — | NS | NS |
| B8 256M off | nvdriver | 0->1 | 0 | — | DR | DR |
| B8 256M off | nvdriver | 1->0 | 0 | — | DR | DR |
| B8 256M off | stock before handoff | 0->1 | 0 | — | NS | NS |
| B8 256M off | stock before handoff | 1->0 | 0 | — | NS | NS |
| B8 256M on | nvdriver | 0->1 | 1 | 262144 | OK | OK |
| B8 256M on | nvdriver | 1->0 | 1 | 262144 | OK | OK |
| B8 256M on | stock before handoff | 0->1 | 0 | — | NS | NS |
| B8 256M on | stock before handoff | 1->0 | 0 | — | NS | NS |
| B8 16G on | nvdriver | 0->1 | 1 | 262144 | OK | OK |
| B8 16G on | nvdriver | 1->0 | 1 | 262144 | OK | OK |
| B8 16G on | stock before handoff | 0->1 | 0 | — | NS | NS |
| B8 16G on | stock before handoff | 1->0 | 0 | — | NS | NS |
| B8 16G off | nvdriver | 0->1 | 0 | — | DR | DR |
| B8 16G off | nvdriver | 1->0 | 0 | — | DR | DR |
| B8 16G off | stock before handoff | 0->1 | 0 | — | NS | NS |
| B8 16G off | stock before handoff | 1->0 | 0 | — | NS | NS |
| PR294 16G on | nvdriver | 0->1 | 1 | 262144 | OK | OK |
| PR294 16G on | nvdriver | 1->0 | 1 | 262144 | OK | OK |
| PR294 16G on | stock before handoff | 0->1 | 0 | — | NS | NS |
| PR294 16G on | stock before handoff | 1->0 | 0 | — | NS | NS |
| PR294 16G off | nvdriver | 0->1 | 0 | — | DR | DR |
| PR294 16G off | nvdriver | 1->0 | 0 | — | DR | DR |
| PR294 16G off | stock before handoff | 0->1 | 0 | — | NS | NS |
| PR294 16G off | stock before handoff | 1->0 | 0 | — | NS | NS |
| Stock 16G | stock | 0->1 | 0 | — | NS | NS |
| Stock 16G | stock | 1->0 | 0 | — | NS | NS |
| PR360 16G off | nvdriver | 0->1 | 0 | — | DR | DR |
| PR360 16G off | nvdriver | 1->0 | 0 | — | DR | DR |
| PR360 16G off | stock before handoff | 0->1 | 0 | — | NS | NS |
| PR360 16G off | stock before handoff | 1->0 | 0 | — | NS | NS |
| PR383 on PR294 16G off | nvdriver | 0->1 | 0 | — | DR | DR |
| PR383 on PR294 16G off | nvdriver | 1->0 | 0 | — | DR | DR |
| PR383 on PR294 16G off | stock before handoff | 0->1 | 0 | — | NS | NS |
| PR383 on PR294 16G off | stock before handoff | 1->0 | 0 | — | NS | NS |

## Driver controls

| Configuration | Test | Device or route | Input | Result | Units or observation |
| --- | --- | --- | --- | --- | --- |
| PR294 build 9 | CPU control cache lookup | Desktop CPU | first | 10.72 | median ns per lookup over 9 paired runs |
| PR400 on PR294 | CPU control cache lookup | Desktop CPU | first | 9.59 | median ns per lookup over 9 paired runs |
| PR294 build 9 | CPU control cache lookup | Desktop CPU | middle | 35.84 | median ns per lookup over 9 paired runs |
| PR400 on PR294 | CPU control cache lookup | Desktop CPU | middle | 21.15 | median ns per lookup over 9 paired runs |
| PR294 build 9 | CPU control cache lookup | Desktop CPU | last | 62.50 | median ns per lookup over 9 paired runs |
| PR400 on PR294 | CPU control cache lookup | Desktop CPU | last | 34.22 | median ns per lookup over 9 paired runs |
| PR294 build 9 | CPU control cache lookup | Desktop CPU | miss | 29.22 | median ns per lookup over 9 paired runs |
| PR400 on PR294 | CPU control cache lookup | Desktop CPU | miss | 30.01 | median ns per lookup over 9 paired runs |
| PR294 build 9 | CPU control cache lookup | Desktop CPU | mixed | 36.20 | median ns per lookup over 9 paired runs |
| PR400 on PR294 | CPU control cache lookup | Desktop CPU | mixed | 21.58 | median ns per lookup over 9 paired runs |
| Upstream before #403 | CPU global fallback lookup | Desktop CPU | first | 2.56 | median ns per lookup over 9 paired runs |
| PR403 | CPU global fallback lookup | Desktop CPU | first | 3.35 | median ns per lookup over 9 paired runs |
| Upstream before #403 | CPU global fallback lookup | Desktop CPU | early_7 | 4.01 | median ns per lookup over 9 paired runs |
| PR403 | CPU global fallback lookup | Desktop CPU | early_7 | 2.88 | median ns per lookup over 9 paired runs |
| Upstream before #403 | CPU global fallback lookup | Desktop CPU | early_15 | 5.55 | median ns per lookup over 9 paired runs |
| PR403 | CPU global fallback lookup | Desktop CPU | early_15 | 5.97 | median ns per lookup over 9 paired runs |
| Upstream before #403 | CPU global fallback lookup | Desktop CPU | early_31 | 8.81 | median ns per lookup over 9 paired runs |
| PR403 | CPU global fallback lookup | Desktop CPU | early_31 | 6.11 | median ns per lookup over 9 paired runs |
| Upstream before #403 | CPU global fallback lookup | Desktop CPU | middle | 233.26 | median ns per lookup over 9 paired runs |
| PR403 | CPU global fallback lookup | Desktop CPU | middle | 9.73 | median ns per lookup over 9 paired runs |
| Upstream before #403 | CPU global fallback lookup | Desktop CPU | last | 474.73 | median ns per lookup over 9 paired runs |
| PR403 | CPU global fallback lookup | Desktop CPU | last | 6.28 | median ns per lookup over 9 paired runs |
| Upstream before #403 | CPU global fallback lookup | Desktop CPU | miss | 472.67 | median ns per lookup over 9 paired runs |
| PR403 | CPU global fallback lookup | Desktop CPU | miss | 4.23 | median ns per lookup over 9 paired runs |
| Upstream before #403 | CPU global fallback lookup | Desktop CPU | mixed | 237.10 | median ns per lookup over 9 paired runs |
| PR403 | CPU global fallback lookup | Desktop CPU | mixed | 7.00 | median ns per lookup over 9 paired runs |
| PR294 build 9 | CPU resource handle lookup | Desktop CPU | 32 | 18.89 | objects, median ns per lookup over 7 runs |
| PR294 build 9 | CPU resource handle lookup | Desktop CPU | 256 | 126.21 | objects, median ns per lookup over 7 runs |
| Upstream before #383 | CPU resource handle lookup | Desktop CPU | 32 | 18.70 | objects, median ns per lookup over 7 runs |
| Upstream before #383 | CPU resource handle lookup | Desktop CPU | 256 | 124.57 | objects, median ns per lookup over 7 runs |
| PR383 | CPU resource handle lookup | Desktop CPU | 32 | 5.96 | objects, median ns per lookup over 7 runs |
| PR383 | CPU resource handle lookup | Desktop CPU | 256 | 6.55 | objects, median ns per lookup over 7 runs |
| boot10bar16g off | NVML client 615.71.09 | Both GPUs | Process exit | 0 | [N/A], 615.71.09 [N/A], 615.71.09 |
| boot10bar16g off | CUDA client 615.71.09 | 0000:02:00.0 | 305419896 | passed | 64 verified words, CUDA driver API 13040 |
| boot10bar16g off | CUDA client 615.71.09 | 0000:02:00.0 | 2718281828 | passed | 64 verified words, CUDA driver API 13040 |
| boot10bar16g off | CUDA client 615.71.09 | 0000:03:00.0 | 305419896 | passed | 64 verified words, CUDA driver API 13040 |
| boot10bar16g off | CUDA client 615.71.09 | 0000:03:00.0 | 2718281828 | passed | 64 verified words, CUDA driver API 13040 |
| boot10bar16g off | NVML client 620.73.04 | Both GPUs | Process exit | 0 | [N/A], 620.73.04 [N/A], 620.73.04 |
| boot10bar16g off | CUDA client 620.73.04 | 0000:02:00.0 | 305419896 | failed | Exit 1: cuInit: CUDA status 803 |
| boot10bar16g off | CUDA client 620.73.04 | 0000:02:00.0 | 2718281828 | failed | Exit 1: cuInit: CUDA status 803 |
| boot10bar16g off | CUDA client 620.73.04 | 0000:03:00.0 | 305419896 | failed | Exit 1: cuInit: CUDA status 803 |
| boot10bar16g off | CUDA client 620.73.04 | 0000:03:00.0 | 2718281828 | failed | Exit 1: cuInit: CUDA status 803 |
| boot10bar16g off | NVML 615.71.09 initial | 615.71.09 then 620.73.04 | — | 615.71.09 | Initialization status 0, version status 0, 2 GPUs (count status 0) |
| boot10bar16g off | NVML 620.73.04 initial | 615.71.09 then 620.73.04 | — | 620.73.04 | Initialization status 0, version status 0, 2 GPUs (count status 0) |
| boot10bar16g off | NVML 615.71.09 overlap | 615.71.09 then 620.73.04 | — | 615.71.09 | Initialization status 0, version status 0, 2 GPUs (count status 0) |
| boot10bar16g off | NVML 620.73.04 overlap | 615.71.09 then 620.73.04 | — | 620.73.04 | Initialization status 0, version status 0, 2 GPUs (count status 0) |
| boot10bar16g off | NVML 615.71.09 after second closes | 615.71.09 then 620.73.04 | — | 615.71.09 | Initialization status 0, version status 0, 2 GPUs (count status 0) |
| boot10bar16g off | NVML 620.73.04 initial | 620.73.04 then 615.71.09 | — | 620.73.04 | Initialization status 0, version status 0, 2 GPUs (count status 0) |
| boot10bar16g off | NVML 615.71.09 initial | 620.73.04 then 615.71.09 | — | 615.71.09 | Initialization status 0, version status 0, 2 GPUs (count status 0) |
| boot10bar16g off | NVML 620.73.04 overlap | 620.73.04 then 615.71.09 | — | 620.73.04 | Initialization status 0, version status 0, 2 GPUs (count status 0) |
| boot10bar16g off | NVML 615.71.09 overlap | 620.73.04 then 615.71.09 | — | 615.71.09 | Initialization status 0, version status 0, 2 GPUs (count status 0) |
| boot10bar16g off | NVML 620.73.04 after second closes | 620.73.04 then 615.71.09 | — | 620.73.04 | Initialization status 0, version status 0, 2 GPUs (count status 0) |
| boot8bar16g off | NVML client 615.71.09 | Both GPUs | Process exit | 0 | [N/A], 615.71.09 [N/A], 615.71.09 |
| boot8bar16g off | CUDA client 615.71.09 | 0000:02:00.0 | 305419896 | passed | 64 verified words, CUDA driver API 13040 |
| boot8bar16g off | CUDA client 615.71.09 | 0000:02:00.0 | 2718281828 | passed | 64 verified words, CUDA driver API 13040 |
| boot8bar16g off | CUDA client 615.71.09 | 0000:03:00.0 | 305419896 | passed | 64 verified words, CUDA driver API 13040 |
| boot8bar16g off | CUDA client 615.71.09 | 0000:03:00.0 | 2718281828 | passed | 64 verified words, CUDA driver API 13040 |
| boot8bar16g off | NVML client 620.73.04 | Both GPUs | Process exit | 18 | Failed to initialize NVML: Driver/library version mismatch NVML library version: 620.73 |
| boot8bar16g off | CUDA client 620.73.04 | 0000:02:00.0 | 305419896 | failed | Exit 1: cuInit: CUDA status 803 |
| boot8bar16g off | CUDA client 620.73.04 | 0000:02:00.0 | 2718281828 | failed | Exit 1: cuInit: CUDA status 803 |
| boot8bar16g off | CUDA client 620.73.04 | 0000:03:00.0 | 305419896 | failed | Exit 1: cuInit: CUDA status 803 |
| boot8bar16g off | CUDA client 620.73.04 | 0000:03:00.0 | 2718281828 | failed | Exit 1: cuInit: CUDA status 803 |
| boot8bar16g off | NVML 615.71.09 initial | 615.71.09 then 620.73.04 | — | 615.71.09 | Initialization status 0, version status 0, 2 GPUs (count status 0) |
| boot8bar16g off | NVML 620.73.04 initial | 615.71.09 then 620.73.04 | — | — | Initialization status 18 |
| boot8bar16g off | NVML 615.71.09 overlap | 615.71.09 then 620.73.04 | — | 615.71.09 | Initialization status 0, version status 0, 2 GPUs (count status 0) |
| boot8bar16g off | NVML 620.73.04 overlap | 615.71.09 then 620.73.04 | — | — | Initialization status 18 |
| boot8bar16g off | NVML 615.71.09 after second closes | 615.71.09 then 620.73.04 | — | 615.71.09 | Initialization status 0, version status 0, 2 GPUs (count status 0) |
| boot8bar16g off | NVML 620.73.04 initial | 620.73.04 then 615.71.09 | — | — | Initialization status 18 |
| boot8bar16g off | NVML 615.71.09 initial | 620.73.04 then 615.71.09 | — | 615.71.09 | Initialization status 0, version status 0, 2 GPUs (count status 0) |
| boot8bar16g off | NVML 620.73.04 overlap | 620.73.04 then 615.71.09 | — | — | Initialization status 18 |
| boot8bar16g off | NVML 615.71.09 overlap | 620.73.04 then 615.71.09 | — | 615.71.09 | Initialization status 0, version status 0, 2 GPUs (count status 0) |
| boot8bar16g off | NVML 620.73.04 after second closes | 620.73.04 then 615.71.09 | — | — | Initialization status 18 |
| PR294 build 9 | CPU lookup on the PR294 source | Desktop CPU | 32 | 18.44 | objects, median ns per lookup over seven runs |
| PR294 build 9 | CPU lookup on the PR294 source | Desktop CPU | 256 | 125.38 | objects, median ns per lookup over seven runs |
| PR383 on PR294 | CPU lookup on the PR294 source | Desktop CPU | 32 | 6.33 | objects, median ns per lookup over seven runs |
| PR383 on PR294 | CPU lookup on the PR294 source | Desktop CPU | 256 | 6.85 | objects, median ns per lookup over seven runs |
| PR383 upstream | CPU lookup on the PR294 source | Desktop CPU | 32 | 6.08 | objects, median ns per lookup over seven runs |
| PR383 upstream | CPU lookup on the PR294 source | Desktop CPU | 256 | 6.57 | objects, median ns per lookup over seven runs |
| boot12bar16g-off | Native CUDA process | 0000:02:00.0 | 64 | 294.41 | verified words, median ms from process start through context destruction over ten runs |
| boot12bar16g-off | Native CUDA process | 0000:03:00.0 | 64 | 297.78 | verified words, median ms from process start through context destruction over ten runs |
| boot9bar16g-off | Native CUDA process | 0000:02:00.0 | 64 | 307.11 | verified words, median ms from process start through context destruction over ten runs |
| boot9bar16g-off | Native CUDA process | 0000:03:00.0 | 64 | 304.23 | verified words, median ms from process start through context destruction over ten runs |
| Build 8 | 64 KiB R620 plaintext message and two empty entries | CPU fixture | 2 | 0 | Maximum-size element refused with BadLength. Both present empty entries were omitted. |
| Updated PR186 | 64 KiB R620 plaintext message and two empty entries | CPU fixture | 2 | 2 | cases passed |
| Updated PR186 | Firmware header comparison | 620.73.04 | 106 | 0 | differences across seven vendor headers |
| Updated PR361 | Scheduling policy | CPU fixture | — | 39 | cases passed |
| PR373 uvm | Kernel symbol checksum fallback | nvidia-modeset.ko | 108 | 12 | correct checksums, 37 symbols read by fallback |
| PR373 uvm | Default kernel symbol checksum reader | nvidia-modeset.ko | 108 | True | all checksums match the independent section data |
| PR373 modeset | Kernel symbol checksum fallback | nvidia-modeset.ko | 108 | 12 | correct checksums, 37 symbols read by fallback |
| PR373 modeset | Default kernel symbol checksum reader | nvidia-modeset.ko | 108 | True | all checksums match the independent section data |
| PR373 uvm | Kernel symbol checksum fallback | nvidia-uvm.ko | 345 | 39 | correct checksums, 142 symbols read by fallback |
| PR373 uvm | Default kernel symbol checksum reader | nvidia-uvm.ko | 345 | True | all checksums match the independent section data |
| PR373 modeset | Kernel symbol checksum fallback | nvidia-uvm.ko | 345 | 39 | correct checksums, 142 symbols read by fallback |
| PR373 modeset | Default kernel symbol checksum reader | nvidia-uvm.ko | 345 | True | all checksums match the independent section data |
| PR373 uvm | Kernel symbol checksum fallback | nvidia_rs.ko | 218 | 25 | correct checksums, 82 symbols read by fallback |
| PR373 uvm | Default kernel symbol checksum reader | nvidia_rs.ko | 218 | True | all checksums match the independent section data |
| PR373 modeset | Kernel symbol checksum fallback | nvidia_rs.ko | 218 | 25 | correct checksums, 82 symbols read by fallback |
| PR373 modeset | Default kernel symbol checksum reader | nvidia_rs.ko | 218 | True | all checksums match the independent section data |
| boot8bar16g-off | Fragmented cuMemAlloc | 0000:02:00.0 | 5630 | failed | MiB requested. cuMemAlloc scatter, CUDA status 801 |
| boot8bar16g-off | Fragmented cuMemAlloc | 0000:03:00.0 | 5630 | failed | MiB requested. cuMemAlloc scatter, CUDA status 801 |
| boot8bar16g-on | Fragmented cuMemAlloc | 0000:02:00.0 | 5630 | failed | MiB requested. cuMemAlloc scatter, CUDA status 801 |
| boot8bar16g-on | Fragmented cuMemAlloc | 0000:03:00.0 | 5630 | failed | MiB requested. cuMemAlloc scatter, CUDA status 801 |
| boot9bar16g-off | Fragmented cuMemAlloc | 0000:02:00.0 | 5630 | passed | MiB requested. CUDA and VMM checks passed |
| boot9bar16g-off | Fragmented cuMemAlloc | 0000:03:00.0 | 5630 | passed | MiB requested. CUDA and VMM checks passed |
| boot9bar16g-on | Fragmented cuMemAlloc | 0000:02:00.0 | 5630 | passed | MiB requested. CUDA and VMM checks passed |
| boot9bar16g-on | Fragmented cuMemAlloc | 0000:03:00.0 | 5630 | passed | MiB requested. CUDA and VMM checks passed |
| stock-615.71.09-bar16g | Fragmented cuMemAlloc | 0000:02:00.0 | 5782 | passed | MiB requested. CUDA and VMM checks passed |
| stock-615.71.09-bar16g | Fragmented cuMemAlloc | 0000:03:00.0 | 5782 | passed | MiB requested. CUDA and VMM checks passed |
| gb206-boot8bar16g-off-peer-offsets | Sparse remote read/write | 0000:03:00.0 to 0000:02:00.0 | — | unavailable | Peer capability 0 |
| gb206-boot8bar16g-off-peer-offsets | Sparse remote read/write | 0000:02:00.0 to 0000:03:00.0 | — | unavailable | Peer capability 0 |
| gb206-boot8bar16g-on-peer-offsets | Sparse read | 0000:03:00.0 to 0000:02:00.0 | 0 | passed | Byte offset, 4096 bytes verified |
| gb206-boot8bar16g-on-peer-offsets | Sparse write | 0000:03:00.0 to 0000:02:00.0 | 0 | passed | Byte offset, 4096 bytes verified |
| gb206-boot8bar16g-on-peer-offsets | Sparse read | 0000:03:00.0 to 0000:02:00.0 | 4294967296 | passed | Byte offset, 4096 bytes verified |
| gb206-boot8bar16g-on-peer-offsets | Sparse write | 0000:03:00.0 to 0000:02:00.0 | 4294967296 | passed | Byte offset, 4096 bytes verified |
| gb206-boot8bar16g-on-peer-offsets | Sparse read | 0000:03:00.0 to 0000:02:00.0 | 8589934592 | passed | Byte offset, 4096 bytes verified |
| gb206-boot8bar16g-on-peer-offsets | Sparse write | 0000:03:00.0 to 0000:02:00.0 | 8589934592 | passed | Byte offset, 4096 bytes verified |
| gb206-boot8bar16g-on-peer-offsets | Sparse read | 0000:03:00.0 to 0000:02:00.0 | 12884901888 | passed | Byte offset, 4096 bytes verified |
| gb206-boot8bar16g-on-peer-offsets | Sparse write | 0000:03:00.0 to 0000:02:00.0 | 12884901888 | passed | Byte offset, 4096 bytes verified |
| gb206-boot8bar16g-on-peer-offsets | Sparse read | 0000:02:00.0 to 0000:03:00.0 | 0 | passed | Byte offset, 4096 bytes verified |
| gb206-boot8bar16g-on-peer-offsets | Sparse write | 0000:02:00.0 to 0000:03:00.0 | 0 | passed | Byte offset, 4096 bytes verified |
| gb206-boot8bar16g-on-peer-offsets | Sparse read | 0000:02:00.0 to 0000:03:00.0 | 4294967296 | passed | Byte offset, 4096 bytes verified |
| gb206-boot8bar16g-on-peer-offsets | Sparse write | 0000:02:00.0 to 0000:03:00.0 | 4294967296 | passed | Byte offset, 4096 bytes verified |
| gb206-boot8bar16g-on-peer-offsets | Sparse read | 0000:02:00.0 to 0000:03:00.0 | 8589934592 | passed | Byte offset, 4096 bytes verified |
| gb206-boot8bar16g-on-peer-offsets | Sparse write | 0000:02:00.0 to 0000:03:00.0 | 8589934592 | passed | Byte offset, 4096 bytes verified |
| gb206-boot8bar16g-on-peer-offsets | Sparse read | 0000:02:00.0 to 0000:03:00.0 | 12884901888 | passed | Byte offset, 4096 bytes verified |
| gb206-boot8bar16g-on-peer-offsets | Sparse write | 0000:02:00.0 to 0000:03:00.0 | 12884901888 | passed | Byte offset, 4096 bytes verified |
| gb206-boot9bar16g-off-peer-offsets | Sparse remote read/write | 0000:03:00.0 to 0000:02:00.0 | — | unavailable | Peer capability 0 |
| gb206-boot9bar16g-off-peer-offsets | Sparse remote read/write | 0000:02:00.0 to 0000:03:00.0 | — | unavailable | Peer capability 0 |
| gb206-boot9bar16g-on-peer-offsets | Sparse read | 0000:03:00.0 to 0000:02:00.0 | 0 | passed | Byte offset, 4096 bytes verified |
| gb206-boot9bar16g-on-peer-offsets | Sparse write | 0000:03:00.0 to 0000:02:00.0 | 0 | passed | Byte offset, 4096 bytes verified |
| gb206-boot9bar16g-on-peer-offsets | Sparse read | 0000:03:00.0 to 0000:02:00.0 | 4294967296 | passed | Byte offset, 4096 bytes verified |
| gb206-boot9bar16g-on-peer-offsets | Sparse write | 0000:03:00.0 to 0000:02:00.0 | 4294967296 | passed | Byte offset, 4096 bytes verified |
| gb206-boot9bar16g-on-peer-offsets | Sparse read | 0000:03:00.0 to 0000:02:00.0 | 8589934592 | passed | Byte offset, 4096 bytes verified |
| gb206-boot9bar16g-on-peer-offsets | Sparse write | 0000:03:00.0 to 0000:02:00.0 | 8589934592 | passed | Byte offset, 4096 bytes verified |
| gb206-boot9bar16g-on-peer-offsets | Sparse read | 0000:03:00.0 to 0000:02:00.0 | 12884901888 | passed | Byte offset, 4096 bytes verified |
| gb206-boot9bar16g-on-peer-offsets | Sparse write | 0000:03:00.0 to 0000:02:00.0 | 12884901888 | passed | Byte offset, 4096 bytes verified |
| gb206-boot9bar16g-on-peer-offsets | Sparse read | 0000:02:00.0 to 0000:03:00.0 | 0 | passed | Byte offset, 4096 bytes verified |
| gb206-boot9bar16g-on-peer-offsets | Sparse write | 0000:02:00.0 to 0000:03:00.0 | 0 | passed | Byte offset, 4096 bytes verified |
| gb206-boot9bar16g-on-peer-offsets | Sparse read | 0000:02:00.0 to 0000:03:00.0 | 4294967296 | passed | Byte offset, 4096 bytes verified |
| gb206-boot9bar16g-on-peer-offsets | Sparse write | 0000:02:00.0 to 0000:03:00.0 | 4294967296 | passed | Byte offset, 4096 bytes verified |
| gb206-boot9bar16g-on-peer-offsets | Sparse read | 0000:02:00.0 to 0000:03:00.0 | 8589934592 | passed | Byte offset, 4096 bytes verified |
| gb206-boot9bar16g-on-peer-offsets | Sparse write | 0000:02:00.0 to 0000:03:00.0 | 8589934592 | passed | Byte offset, 4096 bytes verified |
| gb206-boot9bar16g-on-peer-offsets | Sparse read | 0000:02:00.0 to 0000:03:00.0 | 12884901888 | passed | Byte offset, 4096 bytes verified |
| gb206-boot9bar16g-on-peer-offsets | Sparse write | 0000:02:00.0 to 0000:03:00.0 | 12884901888 | passed | Byte offset, 4096 bytes verified |
| Stock 256M | stock native CUDA | 0000:02:00.0 | 2718281828 | 64 | verified 32-bit words |
| Stock 256M | stock native CUDA | 0000:02:00.0 | 305419896 | 64 | verified 32-bit words |
| Stock 256M | stock native CUDA | 0000:03:00.0 | 2718281828 | 64 | verified 32-bit words |
| Stock 256M | stock native CUDA | 0000:03:00.0 | 305419896 | 64 | verified 32-bit words |
| B7 256M | stock before handoff native CUDA | 0000:03:00.0 | 305419896 | 64 | verified 32-bit words |
| B7 256M | stock before handoff native CUDA | 0000:03:00.0 | 2718281828 | 64 | verified 32-bit words |
| B7 256M | stock before handoff native CUDA | 0000:02:00.0 | 305419896 | 64 | verified 32-bit words |
| B7 256M | stock before handoff native CUDA | 0000:02:00.0 | 2718281828 | 64 | verified 32-bit words |
| B7 256M | Firmware first open | 0000:03:00.0 | — | 3.53 | seconds |
| B7 256M | nvdriver native CUDA | 0000:03:00.0 | 305419896 | 64 | verified 32-bit words |
| B7 256M | nvdriver native CUDA | 0000:03:00.0 | 2718281828 | 64 | verified 32-bit words |
| B7 256M | Firmware first open | 0000:02:00.0 | — | 2.82 | seconds |
| B7 256M | nvdriver native CUDA | 0000:02:00.0 | 305419896 | 64 | verified 32-bit words |
| B7 256M | nvdriver native CUDA | 0000:02:00.0 | 2718281828 | 64 | verified 32-bit words |
| B8 256M off | stock before handoff native CUDA | 0000:03:00.0 | 305419896 | 64 | verified 32-bit words |
| B8 256M off | stock before handoff native CUDA | 0000:03:00.0 | 2718281828 | 64 | verified 32-bit words |
| B8 256M off | stock before handoff native CUDA | 0000:02:00.0 | 305419896 | 64 | verified 32-bit words |
| B8 256M off | stock before handoff native CUDA | 0000:02:00.0 | 2718281828 | 64 | verified 32-bit words |
| B8 256M off | Firmware first open | 0000:03:00.0 | — | 2.79 | seconds |
| B8 256M off | nvdriver native CUDA | 0000:03:00.0 | 305419896 | 64 | verified 32-bit words |
| B8 256M off | nvdriver native CUDA | 0000:03:00.0 | 2718281828 | 64 | verified 32-bit words |
| B8 256M off | Firmware first open | 0000:02:00.0 | — | 2.80 | seconds |
| B8 256M off | nvdriver native CUDA | 0000:02:00.0 | 305419896 | 64 | verified 32-bit words |
| B8 256M off | nvdriver native CUDA | 0000:02:00.0 | 2718281828 | 64 | verified 32-bit words |
| B8 256M on | stock before handoff native CUDA | 0000:03:00.0 | 305419896 | 64 | verified 32-bit words |
| B8 256M on | stock before handoff native CUDA | 0000:03:00.0 | 2718281828 | 64 | verified 32-bit words |
| B8 256M on | stock before handoff native CUDA | 0000:02:00.0 | 305419896 | 64 | verified 32-bit words |
| B8 256M on | stock before handoff native CUDA | 0000:02:00.0 | 2718281828 | 64 | verified 32-bit words |
| B8 256M on | Firmware first open | 0000:03:00.0 | — | 3.52 | seconds |
| B8 256M on | nvdriver native CUDA | 0000:03:00.0 | 305419896 | 64 | verified 32-bit words |
| B8 256M on | nvdriver native CUDA | 0000:03:00.0 | 2718281828 | 64 | verified 32-bit words |
| B8 256M on | Firmware first open | 0000:02:00.0 | — | 3.47 | seconds |
| B8 256M on | nvdriver native CUDA | 0000:02:00.0 | 305419896 | 64 | verified 32-bit words |
| B8 256M on | nvdriver native CUDA | 0000:02:00.0 | 2718281828 | 64 | verified 32-bit words |
| B8 16G on | stock before handoff native CUDA | 0000:03:00.0 | 305419896 | 64 | verified 32-bit words |
| B8 16G on | stock before handoff native CUDA | 0000:03:00.0 | 2718281828 | 64 | verified 32-bit words |
| B8 16G on | stock before handoff native CUDA | 0000:02:00.0 | 305419896 | 64 | verified 32-bit words |
| B8 16G on | stock before handoff native CUDA | 0000:02:00.0 | 2718281828 | 64 | verified 32-bit words |
| B8 16G on | Firmware first open | 0000:03:00.0 | — | 2.85 | seconds |
| B8 16G on | nvdriver native CUDA | 0000:03:00.0 | 305419896 | 64 | verified 32-bit words |
| B8 16G on | nvdriver native CUDA | 0000:03:00.0 | 2718281828 | 64 | verified 32-bit words |
| B8 16G on | Firmware first open | 0000:02:00.0 | — | 2.85 | seconds |
| B8 16G on | nvdriver native CUDA | 0000:02:00.0 | 305419896 | 64 | verified 32-bit words |
| B8 16G on | nvdriver native CUDA | 0000:02:00.0 | 2718281828 | 64 | verified 32-bit words |
| B8 16G off | stock before handoff native CUDA | 0000:03:00.0 | 305419896 | 64 | verified 32-bit words |
| B8 16G off | stock before handoff native CUDA | 0000:03:00.0 | 2718281828 | 64 | verified 32-bit words |
| B8 16G off | stock before handoff native CUDA | 0000:02:00.0 | 305419896 | 64 | verified 32-bit words |
| B8 16G off | stock before handoff native CUDA | 0000:02:00.0 | 2718281828 | 64 | verified 32-bit words |
| B8 16G off | Firmware first open | 0000:03:00.0 | — | 2.89 | seconds |
| B8 16G off | nvdriver native CUDA | 0000:03:00.0 | 305419896 | 64 | verified 32-bit words |
| B8 16G off | nvdriver native CUDA | 0000:03:00.0 | 2718281828 | 64 | verified 32-bit words |
| B8 16G off | Firmware first open | 0000:02:00.0 | — | 2.81 | seconds |
| B8 16G off | nvdriver native CUDA | 0000:02:00.0 | 305419896 | 64 | verified 32-bit words |
| B8 16G off | nvdriver native CUDA | 0000:02:00.0 | 2718281828 | 64 | verified 32-bit words |
| PR294 16G on | stock before handoff native CUDA | 0000:03:00.0 | 305419896 | 64 | verified 32-bit words |
| PR294 16G on | stock before handoff native CUDA | 0000:03:00.0 | 2718281828 | 64 | verified 32-bit words |
| PR294 16G on | stock before handoff native CUDA | 0000:02:00.0 | 305419896 | 64 | verified 32-bit words |
| PR294 16G on | stock before handoff native CUDA | 0000:02:00.0 | 2718281828 | 64 | verified 32-bit words |
| PR294 16G on | Firmware first open | 0000:03:00.0 | — | 2.86 | seconds |
| PR294 16G on | nvdriver native CUDA | 0000:03:00.0 | 305419896 | 64 | verified 32-bit words |
| PR294 16G on | nvdriver native CUDA | 0000:03:00.0 | 2718281828 | 64 | verified 32-bit words |
| PR294 16G on | Firmware first open | 0000:02:00.0 | — | 2.84 | seconds |
| PR294 16G on | nvdriver native CUDA | 0000:02:00.0 | 305419896 | 64 | verified 32-bit words |
| PR294 16G on | nvdriver native CUDA | 0000:02:00.0 | 2718281828 | 64 | verified 32-bit words |
| PR294 16G off | stock before handoff native CUDA | 0000:03:00.0 | 305419896 | 64 | verified 32-bit words |
| PR294 16G off | stock before handoff native CUDA | 0000:03:00.0 | 2718281828 | 64 | verified 32-bit words |
| PR294 16G off | stock before handoff native CUDA | 0000:02:00.0 | 305419896 | 64 | verified 32-bit words |
| PR294 16G off | stock before handoff native CUDA | 0000:02:00.0 | 2718281828 | 64 | verified 32-bit words |
| PR294 16G off | Firmware first open | 0000:03:00.0 | — | 3.13 | seconds |
| PR294 16G off | nvdriver native CUDA | 0000:03:00.0 | 305419896 | 64 | verified 32-bit words |
| PR294 16G off | nvdriver native CUDA | 0000:03:00.0 | 2718281828 | 64 | verified 32-bit words |
| PR294 16G off | Firmware first open | 0000:02:00.0 | — | 3.47 | seconds |
| PR294 16G off | nvdriver native CUDA | 0000:02:00.0 | 305419896 | 64 | verified 32-bit words |
| PR294 16G off | nvdriver native CUDA | 0000:02:00.0 | 2718281828 | 64 | verified 32-bit words |
| Stock 16G | NVML client 615.71.09 | Both GPUs | Process exit | 0 | 00000000:02:00.0, 615.71.09 00000000:03:00.0, 615.71.09 |
| Stock 16G | CUDA client 615.71.09 | 0000:02:00.0 | 305419896 | passed | 64 verified words, CUDA driver API 13040 |
| Stock 16G | CUDA client 615.71.09 | 0000:02:00.0 | 2718281828 | passed | 64 verified words, CUDA driver API 13040 |
| Stock 16G | CUDA client 615.71.09 | 0000:03:00.0 | 305419896 | passed | 64 verified words, CUDA driver API 13040 |
| Stock 16G | CUDA client 615.71.09 | 0000:03:00.0 | 2718281828 | passed | 64 verified words, CUDA driver API 13040 |
| Stock 16G | NVML client 620.73.04 | Both GPUs | Process exit | 18 | Failed to initialize NVML: Driver/library version mismatch NVML library version: 620.73 |
| Stock 16G | CUDA client 620.73.04 | 0000:02:00.0 | 305419896 | passed | 64 verified words, CUDA driver API 13050 |
| Stock 16G | CUDA client 620.73.04 | 0000:02:00.0 | 2718281828 | passed | 64 verified words, CUDA driver API 13050 |
| Stock 16G | CUDA client 620.73.04 | 0000:03:00.0 | 305419896 | passed | 64 verified words, CUDA driver API 13050 |
| Stock 16G | CUDA client 620.73.04 | 0000:03:00.0 | 2718281828 | passed | 64 verified words, CUDA driver API 13050 |
| Stock 16G | stock native CUDA | 0000:02:00.0 | 2718281828 | 64 | verified 32-bit words |
| Stock 16G | stock native CUDA | 0000:02:00.0 | 305419896 | 64 | verified 32-bit words |
| Stock 16G | stock native CUDA | 0000:03:00.0 | 2718281828 | 64 | verified 32-bit words |
| Stock 16G | stock native CUDA | 0000:03:00.0 | 305419896 | 64 | verified 32-bit words |
| PR360 16G off | stock before handoff native CUDA | 0000:03:00.0 | 305419896 | 64 | verified 32-bit words |
| PR360 16G off | stock before handoff native CUDA | 0000:03:00.0 | 2718281828 | 64 | verified 32-bit words |
| PR360 16G off | stock before handoff native CUDA | 0000:02:00.0 | 305419896 | 64 | verified 32-bit words |
| PR360 16G off | stock before handoff native CUDA | 0000:02:00.0 | 2718281828 | 64 | verified 32-bit words |
| PR360 16G off | Firmware first open | 0000:03:00.0 | — | 2.88 | seconds |
| PR360 16G off | nvdriver native CUDA | 0000:03:00.0 | 305419896 | 64 | verified 32-bit words |
| PR360 16G off | nvdriver native CUDA | 0000:03:00.0 | 2718281828 | 64 | verified 32-bit words |
| PR360 16G off | Firmware first open | 0000:02:00.0 | — | 2.84 | seconds |
| PR360 16G off | nvdriver native CUDA | 0000:02:00.0 | 305419896 | 64 | verified 32-bit words |
| PR360 16G off | nvdriver native CUDA | 0000:02:00.0 | 2718281828 | 64 | verified 32-bit words |
| PR383 on PR294 16G off | stock before handoff native CUDA | 0000:03:00.0 | 305419896 | 64 | verified 32-bit words |
| PR383 on PR294 16G off | stock before handoff native CUDA | 0000:03:00.0 | 2718281828 | 64 | verified 32-bit words |
| PR383 on PR294 16G off | stock before handoff native CUDA | 0000:02:00.0 | 305419896 | 64 | verified 32-bit words |
| PR383 on PR294 16G off | stock before handoff native CUDA | 0000:02:00.0 | 2718281828 | 64 | verified 32-bit words |
| PR383 on PR294 16G off | Firmware first open | 0000:03:00.0 | — | 2.78 | seconds |
| PR383 on PR294 16G off | nvdriver native CUDA | 0000:03:00.0 | 305419896 | 64 | verified 32-bit words |
| PR383 on PR294 16G off | nvdriver native CUDA | 0000:03:00.0 | 2718281828 | 64 | verified 32-bit words |
| PR383 on PR294 16G off | Firmware first open | 0000:02:00.0 | — | 2.77 | seconds |
| PR383 on PR294 16G off | nvdriver native CUDA | 0000:02:00.0 | 305419896 | 64 | verified 32-bit words |
| PR383 on PR294 16G off | nvdriver native CUDA | 0000:02:00.0 | 2718281828 | 64 | verified 32-bit words |
| Build 2 | First physical open | GPU 03 | — | 10.97 | Connection timed out |
| Build 3 | First physical open | GPU 03 | — | 3.49 | seconds |
| Build 4 | First physical open | GPU 03 | — | 3.57 | seconds |
| Build 4 | cuInit | GPU 03 | — | 100 | observed status or count |
| Build 4 | native_kernel_launched | GPU 03 | — | False | observed status or count |
| Build 5 | First physical open | GPU 03 | — | 2.85 | seconds |
| Build 5 | cuInit | GPU 03 | — | 0 | observed status or count |
| Build 5 | cuCtxCreate | GPU 03 | — | 401 | observed status or count |
| Build 5 | verified_calculations | GPU 03 | — | 0 | observed status or count |
| Build 6 | First physical open | GPU 03 | — | 2.84 | seconds |
| Build 6 | verified_calculations | GPU 03 | — | 0 | observed status or count |
| Build 6 | exit | GPU 03 | — | 124 | observed status or count |
| small_window_build7 | Peer scratch mapping | 0000:02:00.0 | 685768704 | {"owner": "0x0", "peer": "0x56"} | 2097152 bytes |
| large_window_build8 | Peer scratch mapping | 0000:02:00.0 | 685768704 | {"0000:02:00.0": "0x0", "0000:03:00.0": "0x0"} | 2097152 bytes |
