"""Replay the two-Blackwell llama.cpp chat case from the November 4 local harness."""
import ast
from contextlib import redirect_stdout
from functools import partial
import hashlib
import io
import json
import math
import os
from pathlib import Path
import re
import runpy
import shutil
import socket
import subprocess
import sys
from unittest.mock import patch
import urllib.request


def two_card_case(source, no_draft=False):
    assignments = [n for n in ast.walk(ast.parse(source)) if isinstance(n, ast.Assign)
                   and any(isinstance(target, ast.Name) and target.id == "tests" for target in n.targets)]
    [assignment] = assignments
    [case] = [row for row in ast.literal_eval(assignment.value) if row[0] == "2gpu_blackwell_only_q4_ubatch1024_spec5"]
    name, flags = case
    if no_draft:
        if flags[-4:] != ["--spec-type", "draft-mtp", "--spec-draft-n-max", "5"]:
            raise ValueError("The historical draft settings have changed")
        flags = flags[:-4]
    return name, flags


def server_failure(log):
    match = re.search(r"failed to allocate (CUDA\d+) buffer of size (\d+)", log)
    if match:
        return dict(device=match[1], allocation_bytes=int(match[2]), kv_cache="failed to allocate buffer for kv cache" in log,
                    mtp_context="failed to create MTP context" in log)
    return None


def valid_metrics(row):
    return (isinstance(row, dict) and isinstance(row.get("prompt_tokens"), int) and row["prompt_tokens"] > 0
            and isinstance(row.get("gen_tokens"), int) and 0 < row["gen_tokens"] <= 150
            and all(isinstance(row.get(key), (float, int)) and math.isfinite(row[key]) and row[key] > 0
                    for key in ("prefill_tps", "decode_tps")))


def recording_open(opener, destination, request, **kwargs):
    response = opener(request, **kwargs)
    if request.get_method() != "POST":
        return response
    with response:
        body = response.read()
    destination.write_bytes(body)
    return io.BytesIO(body)


def sha(path):
    with Path(path).open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


if __name__ == "__main__":
    if len(sys.argv) not in (3, 4) or (len(sys.argv) == 4 and sys.argv[3] != "--no-draft"):
        sys.exit("Pass a new result directory, the driver identity, and optionally --no-draft.")
    no_draft = sys.argv[3:] == ["--no-draft"]
    out, driver = Path(sys.argv[1]), sys.argv[2]
    if os.getuid() != 1000 or {name for _, name in socket.if_nameindex()} != {"lo"}:
        sys.exit("The historical chat replay requires the benchmark account and an isolated loopback.")
    source = Path("<local-path>")
    source_sha = sha(source)
    if source_sha != "abaddc6e41b56c93f7ac86ac9656cce77d3be6a100faaf57a6c45294466d3926":
        sys.exit("The saved November harness has changed.")
    name, flags = two_card_case(source.read_text(), no_draft=no_draft)
    old = runpy.run_path(str(source))
    model_sha, server_sha = sha(old["MODEL"]), sha(old["BIN"])
    pins = Path(__file__).resolve().parents[1] / "gb206-boot8-llama-inputs.sha256"
    model_pin, = (s.split()[0] for s in pins.read_text().splitlines() if s.split(maxsplit=1)[1] == old["MODEL"])
    if (model_sha != model_pin
            or server_sha != "2f031f614399c7f375addee00aa4f70d24ba9166cd30795bfd3e592b4325c141"):
        sys.exit("The selected model or server differs from the paired experiment.")
    cards = ["0000:02:00.0", "0000:03:00.0"]
    order = Path(__file__).resolve().parents[2] / "evidence/cuda_device_order.py"
    os.environ["CUDA_DEVICE_ORDER"] = "PCI_BUS_ID"
    os.environ["no_proxy"] = "127.0.0.1,localhost"
    os.environ.pop("CUDA_VISIBLE_DEVICES", None)
    os.environ.pop("GGML_CUDA_P2P", None)
    os.environ["CUDA_VISIBLE_DEVICES"] = subprocess.check_output(
        [sys.executable, order, "--visible-devices", *cards], text=True).strip()
    out.mkdir(exist_ok=False)
    raw = out / "private"
    raw.mkdir(mode=0o700)
    reply_file = raw / "reply.json"
    record = partial(recording_open, urllib.request.urlopen, reply_file)
    with (raw / "harness.log").open("w") as log, redirect_stdout(log), patch.object(urllib.request, "urlopen", record):
        measured = old["run_bench"](name, flags)
    source_log = Path("/tmp", f"bench_{name}.log")
    shutil.copyfile(source_log, raw / "server.log")
    old_scores = Path("<local-path>")
    previous = json.loads(old_scores.read_text())
    score = next((r for r in previous if r["name"] == name), None)
    result = dict(case=name, variant="draft-disabled" if no_draft else "original", driver=driver,
                  gpu_order=cards, app_peer_policy="unset", context_tokens=150000,
                  maximum_generated_tokens=150, historical_harness_sha256=source_sha, server_sha256=server_sha,
                  model_sha256=model_sha, prompt_sha256=hashlib.sha256(old["PROMPT"].encode()).hexdigest(),
                  fixture_flags=flags, flash_attention="on", jinja=True, temperature=0.0,
                  archived_score=score, historical_scores_sha256=sha(old_scores),
                  status="ran" if valid_metrics(measured) else "failed",
                  measured=measured, server_log_sha256=sha(source_log), response_text_hash_recorded=False)
    if reply_file.exists():
        reply = json.loads(reply_file.read_bytes())
        message = reply["choices"][0]["message"]
        text = {k: v for k, v in message.items() if k in ("content", "reasoning_content") and isinstance(v, str)}
        if text:
            result.update(response_text_hash_recorded=True, response_usage=reply.get("usage"),
                          output_text_sha256=hashlib.sha256(json.dumps(text, sort_keys=True).encode()).hexdigest())
    if result["status"] == "failed":
        result["allocation_failure"] = server_failure(source_log.read_text(errors="replace"))
        lines = (raw / "harness.log").read_text().splitlines()
        result["stop_reason"] = next((s for s in lines if s.startswith(("Timeout waiting for server ready",
                                        "Process exited early","Request failed:"))), "incomplete timing counters")
    (out / "llama-historical-result.json").write_text(json.dumps(result, indent=2) + "\n")
    print(name, result["status"])
