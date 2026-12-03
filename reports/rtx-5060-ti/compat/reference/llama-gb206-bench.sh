#!/usr/bin/env bash
set -euo pipefail
compat=$(cd -- "$(dirname -- "$0")/.." && pwd)
timeout_s=300
case ${1:-qwen} in
    qwen|qwen-nccl-off) model=<local-path>; prompt=512; generate=128; repetitions=3 ;;
    qwen-27b|qwen-27b-nccl-off|qwen-27b-pp4096|qwen-27b-pp16384)
        model=<local-path>
        prompt=512; generate=128; repetitions=5
        if [[ $1 == qwen-27b-pp* ]]; then
            prompt=${1#qwen-27b-pp}
            generate=0
            timeout_s=1200
        fi ;;
    stories|stories-text) model=toolchain/stories15M-q4_0.gguf; prompt=128; generate=64; repetitions=15 ;;
    *) echo "Unknown llama-bench workload: $1" >&2; exit 2 ;;
esac
if ! awk -v model="$model" '
    $2 == model { selected = 1 }
    $2 == model || $2 !~ /\.gguf$/ { print }
    END { exit !selected }
' "$compat/gb206-boot8-llama-inputs.sha256" | sha256sum --check --quiet -; then
    echo 'Input hash verification failed before llama.cpp started' >&2
    exit 65
fi
ulimit -c 0
# llama.cpp treats even a zero value of GGML_CUDA_P2P as a request for peer access.
export CUDA_DEVICE_ORDER=PCI_BUS_ID
unset CUDA_VISIBLE_DEVICES
ordinals=$(python3 "$compat/../evidence/cuda_device_order.py" --visible-devices 0000:02:00.0 0000:03:00.0)
export CUDA_VISIBLE_DEVICES="$ordinals"
bin=<local-path>
if [[ ${1:-qwen} == *-nccl-off ]]; then
    bin=toolchain/llama-gb206-nccl-off/bin
    sha256sum --check --quiet "$compat/gb206-boot8-llama-nccl-off-inputs.sha256" || exit 65
fi
if [[ ${1:-qwen} == stories-text ]]; then
    exec timeout -k 8 300 "$bin/llama-completion" -m "$model" -dev CUDA0,CUDA1 -ngl 99 -sm layer -ts 1,1 \
        -c 128 -b 128 -ub 128 -n 32 --temp 0 --seed 42 --no-display-prompt --no-conversation --simple-io \
        -p 'Once upon a time, a little'
fi
exec timeout -k 8 "$timeout_s" "$bin/llama-bench" -m "$model" -dev CUDA0/CUDA1 -ngl 99 -sm layer -ts 1/1 -p "$prompt" -n "$generate" -r "$repetitions" -v -o json
