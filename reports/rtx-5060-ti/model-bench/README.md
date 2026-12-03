# Replaying the RTX 5060 Ti model tests

The 31 cases reproduce the November 25 benchmark. They include eight Qwen NVFP4 controls, twelve NVFP4 follow-ups, four Qwen IQ3 trials, four matched DeepSeek trials and three native DeepSeek phases. The original hardware used two RTX 5060 Ti cards, NVIDIA 615.71.09, CUDA 13.4 and a 180 W limit per card. [Case matrix](plan.json) · [Historical Qwen results](../prior-basalt/results.json) · [Historical DeepSeek results](../prior-basalt/deepseek-decode.json)

The Qwen controls generated 256 tokens from 16,384 and 65,536 input tokens in peer, split, split, peer order. An IQ3 download overlapped two unusually slow 64K decode measurements in the initial sweep. Use the repeated controls for that depth. The separate follow-up variants selected `--peer-exclusive` or `--prefill auto:8192`. The DeepSeek native phases used 15,435 and 61,665 input tokens for the nominal 16K and 64K prompts. [Repeated controls](../prior-basalt/followup-results.json) · [Matched DeepSeek trials](../prior-basalt/matched-qwen-results.json)

## Verify offline

Run these commands from the extracted `model-bench` directory using Python 3.11 or later on Linux.

```sh
python3 -m unittest -v test_replay
python3 replay.py plan
```

The six offline tests verify the matrix, timings and output hashes using the archived measurements and normalized protocol records. Each record contains the selected PCI pair, generated token IDs and completion counters for the published benchmark fixture. The tests also drive child processes through the real benchmark protocol and check that the replay sets its core-file limit to zero. The pinned input token sequences come from the public Basalt source and are included with their license. [Tests](test_replay.py) · [Test log](setup-tests.log) · [Basalt fixtures at the tested revision](https://github.com/jesdga95/basalt/tree/400b411c58031d064812ea21a259b2381acdaa3e/data/bench) · [Fixture license](fixtures-LICENSE.txt)

## Run on GPUs

The runner records the engine's standard error and protocol output for each attempt. It sets a zero core-file limit before starting the engine because a large model's crash image can fill the system drive. New runs record this limit in `run.json`.

Supply the executables listed under `executables` in `pins.json`, relative to this directory. Qwen used a locally modified build. The DeepSeek engine and native benchmark used the separately recorded 400b411c58 build. The runner checks the exact binary hashes before each applicable workload. A different build requires a separately identified comparison. Pass the matching weight paths on the command line. The checked-in hash metadata records the expected pack sizes, published hashes and PLE header and tensor digests. [Artifact pins](pins.json)

```sh
python3 replay.py run --suite qwen-control --limit 1 --driver "$DRIVER" \
  --dq6 "$QWEN_DQ6" --ple "$QWEN_PLE" --verify-weights \
  --peer-log "$PEER_PROBE_LOG" --output "$NEW_RESULTS_DIRECTORY"
```

For a full run, select the desired suites and supply the remaining packs with `--iq3` and `--deepseek`. Use `python3 replay.py --help` for all options. The historical primary card was `0000:02:00.0` and the secondary card was `0000:03:00.0`. The replay sets `CUDA_DEVICE_ORDER=PCI_BUS_ID` and validates both IDs from the model output. The device-order check prints the `CUDA_VISIBLE_DEVICES` selector for those physical cards, including a reversed enumeration. On another host, set `NVDRIVER_BENCH_PCI_PAIR` to its expected ordered PCI IDs and `NVDRIVER_BENCH_CUDA_ORDINALS` to the corresponding selector. Run the offline tests with both overrides unset. [CUDA device-order check](../evidence/cuda_device_order.py)

Each run starts the engine locally with pipes, requests generation and ends it with `QUIT`. The native benchmark also starts its engine as a child process. It needs the matching executable and a system with the required CUDA libraries. No network listener or model service is required. The Qwen switches select how inference is divided. Direct GPU access needs its own hardware check. [Original hardware peer probe](../evidence/stock-peer.log)
