"""Repeat the original two-card IQ3 16K case on stock with nvdriver's observed expert placement."""
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

COMPAT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(COMPAT / "reference"))
from gb206_model_comparison import BENCH, CARDS, completed_family

sys.path.insert(0, str(BENCH))
import replay

CASE = "qwen-iq3-iq3-16384-1"
STOCK = "stock-615.71.09-restored"
DIGEST = "0c3a4514b13f45f6f343fb89d540206cb25afc2050dfcf7e3003b0443140a431"


def counts(measured):
    info = measured["engine_info"]
    primary = int(info["expert_slots_primary"])
    total = int(info["expert_slots"])
    if info["gpus"] != ",".join(CARDS) or not 0 < primary < total:
        raise ValueError("Missing the two physical cards or their expert counts")
    return primary, total - primary


def next_settings(settings, actual, target, peer_mib_per_expert):
    if actual == target:
        return None
    primary, reserve = settings
    if actual[0] != target[0]:
        primary = max(1, round(primary * target[0] / actual[0]))
    return primary, max(128, reserve + round((actual[1] - target[1]) * peer_mib_per_expert))


def generated_tokens(transcript):
    return [token for line in transcript.splitlines() if line.startswith("T ") for token in line.split()[1:]]


def common_prefix(left, right):
    if len(left) != 256 or len(right) != 256:
        raise ValueError("The comparison needs both complete 256-token responses")
    return next((index for index, pair in enumerate(zip(left, right)) if pair[0] != pair[1]), 256)


def reference(folder, driver):
    summary = json.loads((folder / "models/qwen/summary.json").read_text())
    completed_family(summary, "qwen", driver)
    row = next(r for r in summary["cases"] if r["id"] == CASE)
    case = folder / "models/qwen" / CASE
    command = json.loads((case / "command.json").read_text())
    measured = row["measured"]
    transcript = (case / "protocol.txt").read_text()
    if row["status"] != "ran" or replay.parse_protocol(transcript, 16384) != measured:
        raise ValueError("The recorded timing and token hash must reproduce from the original protocol")
    stderr = (case / "stderr.log").read_text()
    nominal, = re.findall(r"^basalt generate: expert cache auto: .* -> (\d+) slots$", stderr, re.M)
    peer, = re.findall(r"^basalt generate: peer GPU 1: \d+ experts, ([\d.]+) GiB", stderr, re.M)
    return command, measured, int(nominal), float(peer) * 1024, generated_tokens(transcript)


def run(stock, off):
    out = stock / "diagnostics/iq3-matched-experts"
    private = out / "private"
    private.mkdir(parents=True, mode=0o700, exist_ok=True)
    result = out / "qwen-cache-control-result.json"
    if result.exists():
        previous = json.loads(result.read_text())
        if previous["driver"] != STOCK or previous["nvdriver_module_sha256"] != DIGEST:
            raise ValueError("Existing cache experiment has a different driver")
        return
    devs = [Path("/sys/bus/pci/devices") / card for card in CARDS]
    if (Path("/sys/module/nvidia/version").read_text().strip() != "615.71.09"
            or any((dev / "driver").resolve().name != "nvidia" or (dev / "resource1").stat().st_size != 256 << 20 for dev in devs)):
        raise ValueError("The stock driver and original 256 MiB windows must be live")
    env = os.environ | {"CUDA_DEVICE_ORDER": "PCI_BUS_ID"}
    env.pop("CUDA_VISIBLE_DEVICES", None)
    order = subprocess.check_output([sys.executable, COMPAT.parent / "evidence/cuda_device_order.py",
                                     "--visible-devices", *CARDS], env=env, text=True).strip()
    if order != replay.CUDA_ENV["CUDA_VISIBLE_DEVICES"] or replay.PAIR != ",".join(CARDS) or replay.check_pins():
        raise ValueError("The ordered CUDA devices, program or inputs changed")
    original, s, _, stock_peer_mib, stock_tokens = reference(stock, STOCK)
    other, n, nominal, off_peer_mib, nvdriver_tokens = reference(off, "boot8-off-" + DIGEST)
    command = original["command"]
    model = Path(command[command.index("--model") + 1])
    profile = Path(command[0]).parents[1] / "data/profiles/qwen4exp-48x512.prof"
    profile_sha = replay.file_digest(profile)
    prompt = replay.prompt(16384, False)
    if (command != other["command"] or model != replay.default_paths()["iq3"]
            or original["prompt_tokens_sha256"] != other["prompt_tokens_sha256"]
            or profile_sha != "c31d790ae2274ad370e5181e680dd6b65c404bf393a3f6d7d8d5f05afd1feb50"
            or hashlib.sha256(prompt.encode()).hexdigest() != original["prompt_tokens_sha256"]
            or replay.asset_status("iq3", model, verify=True) != "ready"):
        raise ValueError("IQ3 input, executable arguments or prompt differ from the canonical case")
    target = counts(n)
    settings = nominal, 600 + round(stock_peer_mib - off_peer_mib)
    report = dict(driver=STOCK, nvdriver_module_sha256=DIGEST, original_case=CASE,
                  prompt_sha256=original["prompt_tokens_sha256"], model_sha256=replay.PINS["assets"]["iq3"]["sha256"],
                  rank_profile_sha256=profile_sha, executable_sha256=replay.file_digest(Path(command[0])),
                  stock_automatic_experts=counts(s), target_nvdriver_experts=target,
                  stock_automatic_output=s["output_tokens_sha256"], nvdriver_automatic_output=n["output_tokens_sha256"],
                  scope="The engine reports expert counts before the prompt. Individual resident IDs and later adaptive moves are unrecorded.",
                  expert_count_order=["primary_gpu", "second_gpu"], attempts=[], status="expert counts differ")
    tried = set()
    for number in range(1, 6):
        if settings in tried:
            break
        tried.add(settings)
        slots, reserve = settings
        child = Path(tempfile.mkdtemp(prefix=f"attempt-{number:02d}-", dir=private))
        args = [*command, "--expert-cache", str(slots), "--peer-reserve-mib", str(reserve)]
        (child / "command.json").write_text(json.dumps(args) + "\n")
        attempt = dict(requested_expert_cache=slots, peer_reserve_mib=reserve,
                       utc_started=datetime.now(timezone.utc).isoformat())
        report["attempts"].append(attempt)
        print(f"Stock IQ3 attempt {number}, cache {slots}, peer reserve {reserve} MiB", flush=True)
        try:
            replay.pipe_trial(args, prompt, child)
            transcript = (child / "protocol.txt").read_text()
            measured = replay.parse_protocol(transcript, 16384)
        except (OSError, RuntimeError, ValueError, subprocess.SubprocessError) as error:
            attempt["error_type"] = type(error).__name__
            report["status"] = "model failed"
            break
        finally:
            attempt["utc_finished"] = datetime.now(timezone.utc).isoformat()
            for filename in ("stderr.log", "protocol.txt"):
                if (child / filename).is_file():
                    attempt[filename.split(".")[0] + "_sha256"] = replay.file_digest(child / filename)
        actual = counts(measured)
        output = measured["output_tokens_sha256"]
        tokens = generated_tokens(transcript)
        attempt.update(observed_experts=actual, output_tokens_sha256=output,
                       decode_tps=measured["decode_tps"], generated_tokens=measured["generated_tokens"],
                       matching_prefix_with_stock=common_prefix(tokens, stock_tokens),
                       matching_prefix_with_nvdriver=common_prefix(tokens, nvdriver_tokens),
                       same_output_as_stock=output == s["output_tokens_sha256"],
                       same_output_as_nvdriver=output == n["output_tokens_sha256"])
        settings = next_settings(settings, actual, target, off_peer_mib / target[1])
        if settings is None:
            report["status"] = "expert counts matched"
            break
    temp = result.with_suffix(".tmp")
    temp.write_text(json.dumps(report, indent=2) + "\n")
    temp.replace(result)
    print(report["status"], len(report["attempts"]), flush=True)


if __name__ == "__main__":
    run(Path(sys.argv[1]), Path(sys.argv[2]))
