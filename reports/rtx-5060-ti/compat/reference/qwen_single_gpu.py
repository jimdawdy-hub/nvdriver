"""Run the first historical Qwen IQ3 16K fixture on PCI 02 alone as a separate diagnostic."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
CARDS = ("0000:02:00.0", "0000:03:00.0")
CASE = "qwen-iq3-iq3-16384-1"


def run(output, driver):
    output.mkdir(parents=True, exist_ok=False)
    record = dict(diagnostic="single-GPU Qwen IQ3 16K", historical_case=CASE, driver=driver,
                  target_pci=CARDS[0], utc_started=datetime.now(timezone.utc).isoformat())
    try:
        env = os.environ | {"CUDA_DEVICE_ORDER": "PCI_BUS_ID"}
        env.pop("CUDA_VISIBLE_DEVICES", None)
        inventory = subprocess.check_output(
            [sys.executable, str(ROOT / "evidence/cuda_device_order.py"), *CARDS], text=True, env=env)
        buses = json.loads(inventory)["cuda_ordinals_in_order"]
        ordinal = buses.index(CARDS[0])
        record.update(cuda_ordinals_in_order=buses, selected_cuda_ordinal=ordinal)
        # The pinned replay reads its expected PCI IDs and visible ordinals at import in this process.
        selection = {"NVDRIVER_BENCH_PCI_PAIR": CARDS[0], "NVDRIVER_BENCH_CUDA_ORDINALS": str(ordinal)}
        previous = {key: os.environ.get(key) for key in selection}
        try:
            os.environ.update(selection)
            replay = runpy.run_path(str(ROOT / "model-bench/replay.py"))
        finally:
            for key, value in previous.items():
                if value is None:
                    os.environ.pop(key, None)
                else:
                    os.environ[key] = value
        if changed := replay["check_pins"]():
            raise ValueError(f"Historical inputs changed: {changed}")
        paths = replay["default_paths"]()
        if (status := replay["asset_status"]("iq3", paths["iq3"], verify=True)) != "ready":
            raise ValueError(f"Qwen IQ3 pack: {status}")
        row = next((r for r in replay["cases"](paths) if r["id"] == CASE), None)
        if row is None:
            raise ValueError(f"Missing historical case {CASE}")
        command = row["command"].copy()
        gpu, mode = command.index("--gpu"), command.index("--gpu-mode")
        if command[gpu + 1] != "0,1" or command[mode + 1] != "peer":
            raise ValueError(f"Unexpected GPU arguments for {CASE}")
        command[gpu + 1] = "0"
        del command[mode:mode + 2]
        pins = replay["PINS"]
        if replay["PORTABLE"]:
            binary_hash = pins["executables"]["qwen/bin/basalt"]
            if replay["file_digest"](Path(command[0])) != binary_hash:
                raise ValueError("Qwen executable SHA-256 mismatch")
        else:
            binary_hash = pins["sha256"][command[0]]
        tokens = replay["prompt"](16384, False)
        reference_hash = row["stock"]["output_tokens_sha256"]
        record.update(command=command, executable_sha256=binary_hash, model_sha256=pins["assets"]["iq3"]["sha256"],
                      prompt_tokens_sha256=hashlib.sha256(tokens.encode()).hexdigest(),
                      two_gpu_reference_output_sha256=reference_hash)
        replay["pipe_trial"](command, tokens, output)
        measured = replay["parse_protocol"]((output / "protocol.txt").read_text(), 16384)
        record.update(status="ran", measured=measured,
                      output_matches_two_gpu_reference=measured["output_tokens_sha256"] == reference_hash)
    except (OSError, subprocess.SubprocessError, RuntimeError, ValueError, KeyError) as error:
        record.update(status="failed", error=str(error))
        stderr = output / "stderr.log"
        if stderr.is_file():
            record["allocator_errors"] = [
                line for line in stderr.read_text(errors="replace").splitlines()
                if re.search(r"\b(?:cudaMalloc\w*|cuMemAlloc\w*|cuMemCreate)\b", line)
                and re.search(r"failed|error|not supported|out of memory", line, re.I)]
    record["utc_finished"] = datetime.now(timezone.utc).isoformat()
    result = output / "single-gpu-qwen-result.json"
    result.write_text(json.dumps(record, indent=2) + "\n")
    print(record["status"], result, flush=True)
    return int(record["status"] != "ran")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--driver", required=True)
    parser.add_argument("--output", type=Path, required=True, help="new directory for this diagnostic")
    args = parser.parse_args()
    raise SystemExit(run(args.output.resolve(), args.driver))
