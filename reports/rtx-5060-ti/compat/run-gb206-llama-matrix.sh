#!/usr/bin/env bash
set -eu -o pipefail
out=${1:?pass a new results directory}
bench=$(dirname -- "$(realpath "$0")")/reference/llama-gb206-bench.sh
models=(qwen stories stories-text)
policies=(default requested)
if [[ $# == 2 && $2 == --nccl-off ]]; then
    models=(qwen-nccl-off)
    policies=(default)
elif [[ $# == 2 && $2 == --qwen-27b ]]; then
    models=(qwen-27b)
elif [[ $# == 2 && $2 == --qwen-27b-prefill ]]; then
    models=(qwen-27b-pp4096 qwen-27b-pp16384)
    policies=(default)
elif [[ $# == 2 && $2 == --qwen-27b-nccl-off ]]; then
    models=(qwen-27b-nccl-off)
    policies=(default)
elif [[ $# != 1 ]]; then
    exit 2
fi
mkdir -- "$out"
mkdir -m 0700 -- "$out/private"
printf 'workload\tapplication_peer_policy\texit_code\n' > "$out/llama-matrix-status.tsv"
failed=0
for model in "${models[@]}"; do
    for policy in "${policies[@]}"; do
        choice=(-u GGML_CUDA_P2P)
        if [[ $policy == requested ]]; then choice=(GGML_CUDA_P2P=1); fi
        prefix="$out/private/$model-$policy"
        rc=0
        env "${choice[@]}" /bin/bash "$bench" "$model" > "$prefix.stdout" 2> "$prefix.stderr" || rc=$?
        printf '%s\t%s\t%s\n' "$model" "$policy" "$rc" >> "$out/llama-matrix-status.tsv"
        if ((rc != 0)); then failed=1; fi
        case $rc in 65|124|137|139) exit "$rc" ;; esac
    done
done
exit "$failed"
