"""Read the six llama.cpp cases and print timing, placement, error and text-hash evidence."""
import csv
import hashlib
import json
from pathlib import Path
import re
import statistics
import sys


def summarize_case(workload, status, stdout, stderr):
    result = {"exit_code": status, "stdout_sha256": hashlib.sha256(stdout).hexdigest()}
    buffers = {gpu: float(n) for gpu, n in re.findall(r"(CUDA[01]) model buffer size\s*=\s*([\d.]+) MiB", stderr)}
    layer = re.search(r"offloaded (\d+)/(\d+) layers to GPU", stderr)
    for gpu, bus in (("CUDA0", "02"), ("CUDA1", "03")):
        if gpu in buffers and (buffers[gpu] <= 0 or not re.search(rf"using device {gpu} .*\(0000:{bus}:00\.0\)", stderr)):
            raise ValueError(f"Unverified model placement on {gpu}")
    if buffers:
        result["model_buffer_MiB"] = buffers
    if layer:
        result["offloaded_layers"] = int(layer[1])
    if status:
        if status == 65 or not stdout.strip() and not stderr.strip():
            raise ValueError("The benchmark stopped before llama.cpp produced workload evidence")
        if b'"samples_ns"' in stdout:
            raise ValueError("Partial timing output needs individual review")
        if "cudaMalloc(&cublas_workspaces[" in stderr:
            result["failed_operation"] = "cuBLAS workspace cudaMalloc"
        elif "cuMemSetAccess(" in stderr:
            result["failed_operation"] = "cuMemSetAccess"
        elif "cudaMalloc failed:" in stderr:
            result["failed_operation"] = "model buffer cudaMalloc"
        if size := re.search(r"failed to allocate CUDA\d+ buffer of size (\d+)", stderr):
            result["failed_allocation_bytes"] = int(size[1])
        if "operation not supported" in stderr:
            result["cuda_error"] = "operation not supported"
        return result
    if workload == "stories-text":
        prompt = re.search(r"prompt eval time\s*=\s*[\d.]+ ms /\s*(\d+) tokens", stderr)
        decode = re.search(r"common_perf_print:\s+eval time\s*=\s*[\d.]+ ms /\s*(\d+) runs", stderr)
        if not stdout.decode().strip() or not prompt or not decode or int(prompt[1]) != 8 or not 1 <= int(decode[1]) <= 31:
            raise ValueError("Missing greedy completion text or token counts")
        return dict(result, prompt_tokens=int(prompt[1]), decode_evaluations=int(decode[1]), stdout_bytes=len(stdout))

    if set(buffers) != {"CUDA0", "CUDA1"}:
        raise ValueError("Missing measured two-card model placement")
    if not layer or int(layer[1]) <= 0 or layer[1] != layer[2]:
        raise ValueError("Model offload did not complete")
    rows = json.loads(stdout)
    prompt, decode, reps = {"qwen": (512, 128, 3), "qwen-27b": (512, 128, 5),
                            "qwen-27b-pp4096": (4096, 0, 5), "qwen-27b-pp16384": (16384, 0, 5),
                            "stories": (128, 64, 15)}[workload.removesuffix("-nccl-off")]
    expected = [(prompt, 0)]
    if decode:
        expected.append((0, decode))
    if [(r["n_prompt"], r["n_gen"]) for r in rows] != expected:
        raise ValueError("Benchmark token counts changed")
    tests = []
    for row in rows:
        ns = row["samples_ns"]
        if ((row["devices"], row["tensor_split"], row["split_mode"]) != ("CUDA0/CUDA1", "1.00/1.00", "layer")
                or len(ns) != reps or not all(isinstance(n, int) and n > 0 for n in ns)):
            raise ValueError("Benchmark device, split or samples changed")
        rates = [(row["n_prompt"] + row["n_gen"]) * 1e9 / n for n in ns]
        tests.append(dict(prompt_tokens=row["n_prompt"], decode_tokens=row["n_gen"], samples_ns=ns,
                          median_tokens_per_second=round(statistics.median(rates), 6)))
    return dict(result, build_commit=rows[0]["build_commit"], tests=tests)


if __name__ == "__main__":
    modes = {(): [(w, p) for w in ("qwen", "stories", "stories-text") for p in ("default", "requested")],
             ("--nccl-off",): [("qwen-nccl-off", "default")],
             ("--qwen-27b",): [("qwen-27b", p) for p in ("default", "requested")],
             ("--qwen-27b-prefill",): [("qwen-27b-pp4096", "default"), ("qwen-27b-pp16384", "default")],
             ("--qwen-27b-nccl-off",): [("qwen-27b-nccl-off", "default")]}
    if len(sys.argv) < 2 or tuple(sys.argv[2:]) not in modes:
        sys.exit("Pass the results directory and optionally --nccl-off, --qwen-27b, --qwen-27b-prefill or --qwen-27b-nccl-off")
    folder = Path(sys.argv[1])
    with (folder / "llama-matrix-status.tsv").open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    pairs = [(r["workload"], r["application_peer_policy"]) for r in rows]
    expected = modes[tuple(sys.argv[2:])]
    if pairs != expected:
        sys.exit("The matrix does not contain the intended cases in order")
    results = []
    for row, (workload, policy) in zip(rows, pairs):
        prefix = folder / "private" / f"{workload}-{policy}"
        data = summarize_case(workload, int(row["exit_code"]), prefix.with_suffix(".stdout").read_bytes(),
                              prefix.with_suffix(".stderr").read_text(errors="replace"))
        results.append(dict(workload=workload, application_peer_policy=policy, **data))
    print(json.dumps(results, indent=2))
