"""Compare the November archive, optional restored stock, and the two nvdriver settings."""
import argparse
import csv
import json
import math
from pathlib import Path
import re
import sys

BENCH = Path(__file__).resolve().parents[2] / "model-bench"
CARDS = ("0000:02:00.0", "0000:03:00.0")


def completed_family(summary, family, driver):
    required = {"qwen": {"dq6", "iq3", "ple"}, "deepseek": {"deepseek"}}[family]
    assets = summary["assets"]
    pins = json.loads((BENCH / "pins.json").read_text())["assets"]
    if (summary["driver"] != driver or not summary["full_weight_hashes_requested"] or set(assets) != required
            or any(assets[k]["status"] != "ready" or any(assets[k].get(field) != value for field, value in pins[k].items())
                   for k in required)):
        raise ValueError(f"Driver or verified weights differ for {family}")
    plan = json.loads((BENCH / "plan.json").read_text())
    rows = plan["cases"] if isinstance(plan, dict) else plan
    expected = [(r["id"], r["suite"]) for r in rows if r["suite"].startswith(family + "-")]
    actual = summary["cases"]
    if (not expected or [(r["id"], r["suite"]) for r in actual] != expected
            or any(r["status"] not in ("ran", "failed") for r in actual)):
        raise ValueError(f"The {family} replay did not attempt every planned case in order")
    return len(actual)


def points(data):
    if isinstance(data, list):
        rows = [(r["test"], r["prompt_tokens"], r["engine_tok_s"]) if "depth_tokens" in r
                else (r["test"], r["tokens"], r["tok_s"]) for r in data]
    else:
        rows = [("prefill", data["prompt_tokens"], data["prefill_tps"]),
                ("decode", data["generated_tokens"], data["decode_tps"])]
    result = {phase: (tokens, rate) for phase, tokens, rate in rows}
    if len(result) != len(rows) or not result or any(tokens <= 0 or not math.isfinite(rate) or rate <= 0
                                                    for tokens, rate in result.values()):
        raise ValueError("Invalid model measurement")
    return result


def observed(record, stock):
    if record["status"] in ("failed", "unavailable"):
        return {}, ""
    if record["status"] != "ran":
        raise ValueError(f"Unfinished model case: {record['status']}")
    measured = record["measured"]
    result = points(measured)
    if result.keys() != points(stock).keys():
        raise ValueError("Model phases differ from the historical case")
    if isinstance(stock, list):
        return result, "unrecorded"
    same = measured["output_tokens_sha256"] == stock["output_tokens_sha256"]
    if record["output_matches_stock"] != same:
        raise ValueError("Output digest and recorded comparison disagree")
    return result, "same" if same else "different"


def read_trial(trial, setting, expected):
    receipt = dict(line.split("=", 1) for line in (trial / "result.txt").read_text().splitlines() if "=" in line)
    module = receipt["module"]
    if receipt["setting"] != setting or not re.fullmatch("[a-f0-9]{64}", module):
        raise ValueError(f"Invalid {setting} trial identity")
    binding = json.loads((trial / "bindings.json").read_text())
    if not binding["replacement_loaded_before"] or binding["bindings"] != dict.fromkeys(CARDS, "nvidia_rs"):
        raise ValueError(f"GPU ownership differs for {setting}")
    builds, records = set(), []
    for suite in ("qwen", "deepseek"):
        summary = json.loads((trial / "models" / suite / "summary.json").read_text())
        tag, mode, digest = summary["driver"].split("-")
        if mode != setting or digest != module:
            raise ValueError(f"Driver or weight verification differs for {suite}")
        completed_family(summary, suite, summary["driver"])
        if summary["kernel"] != binding["kernel"] or summary["expected_gpu_order"] != ",".join(CARDS):
            raise ValueError(f"Kernel or ordered GPU pair differs for {suite}")
        builds.add(tag)
        records.extend(summary["cases"])
    unique = {r["id"]: r for r in records}
    if len(builds) != 1 or len(unique) != len(records) or unique.keys() != expected:
        raise ValueError(f"Mixed builds, missing cases or duplicate results in {trial}")
    return (builds.pop(), module), unique


def stock_identity(trial, *, large_window=False):
    binding = json.loads((trial / "bindings.json").read_text())
    version = (trial / "stock-driver-version.log").read_text().strip()
    if (binding["replacement_loaded_before"] or binding["bindings"] != dict.fromkeys(CARDS, "nvidia")
            or version != "615.71.09"):
        raise ValueError("Current stock driver is not verified on both cards")
    if large_window:
        window = json.loads((trial / "stock-guest-bar1.json").read_text())
        cards = window["gpus"]
        if (window["kernel"] != binding["kernel"] or window["driver"] != version or set(cards) != set(CARDS)
                or any(row["owner"] != "nvidia" or row["bar1_bytes"] != 16 << 30 for row in cards.values())):
            raise ValueError("Stock BAR1 readback, owner, or kernel differs from the 16 GiB control")
    return binding["kernel"], f"stock-{version}-{'bar16g' if large_window else 'restored'}"


def read_current_stock(trial, *, large_window=False):
    kernel, label = stock_identity(trial, large_window=large_window)
    cases = {}
    for family in ("qwen", "deepseek"):
        data = json.loads((trial / "models" / family / "summary.json").read_text())
        completed_family(data, family, label)
        if data["kernel"] != kernel or data["expected_gpu_order"] != ",".join(CARDS):
            raise ValueError("Restored stock kernel or ordered GPU pair differs")
        cases.update((row["id"], row) for row in data["cases"])
    return cases


def same_run_output(left, right):
    if left["status"] != "ran" or right["status"] != "ran":
        return ""
    a, b = left["measured"], right["measured"]
    if isinstance(a, list) and isinstance(b, list):
        return "unrecorded"
    return "same" if a["output_tokens_sha256"] == b["output_tokens_sha256"] else "different"


def verify_window_change(small, large, setting="on", *, first_bytes=256 << 20):
    for trial, size in ((small, first_bytes), (large, 16 << 30)):
        cards = json.loads((trial / "nvdriver-bar1.json").read_text())
        if set(cards) != set(CARDS) or any(card["driver"] != "nvidia_rs" or card["bar1_bytes"] != size for card in cards.values()):
            raise ValueError(f"BAR1 readback differs from the expected size on the GPU pair in {trial}")
    settings = (small / "nvdriver-module-settings.log").read_text().splitlines()
    if settings != (large / "nvdriver-module-settings.log").read_text().splitlines():
        raise ValueError(f"The two peer-{setting} boots have different module settings")
    expected = {"on": {"force_p2p=17", "dyn_bar1_p2p=Y"}, "off": {"force_p2p=0", "dyn_bar1_p2p=N"}}
    if not expected[setting].issubset(settings):
        raise ValueError(f"The live module parameters must match the peer-{setting} policy")
    kernels = {json.loads((trial / "bindings.json").read_text())["kernel"] for trial in (small, large)}
    if len(kernels) != 1:
        raise ValueError(f"The two peer-{setting} boots used different kernels")


def verify_pr294_inputs(original_build, patched_build, original, patched):
    compat = Path(__file__).resolve().parents[1]
    for name, build in (("boot8", original_build), ("boot9", patched_build)):
        digest = (compat / f"gb206-{name}-module.sha256").read_text().split()[0]
        if build != (f"{name}bar16g", digest):
            raise ValueError(f"PR #294 comparison requires the pinned {name} module")
    for key, row in original.items():
        if row["suite"] == "deepseek-native":
            continue
        prompt = row.get("prompt_tokens_sha256", "")
        if not isinstance(prompt, str) or not re.fullmatch("[a-f0-9]{64}", prompt) or patched[key].get("prompt_tokens_sha256") != prompt:
            raise ValueError(f"PR #294 prompt differs for {key}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("off_trial", type=Path)
    parser.add_argument("on_trial", type=Path)
    parser.add_argument("--current-stock", type=Path, help="Include the same-day restored stock trial and output comparisons")
    parser.add_argument("--large-window-on", type=Path, help="Include a peer-on repeat with 16 GiB BAR1 verified on both GPUs")
    parser.add_argument("--large-window-off", type=Path, help="Include a peer-off repeat with 16 GiB BAR1 verified on both GPUs")
    parser.add_argument("--large-window-stock", type=Path, help="Include the stock control with 16 GiB BAR1 on both GPUs")
    parser.add_argument("--pr294-on", type=Path, help="Compare the patched peer-on trial with its full-window build 8 control")
    parser.add_argument("--pr294-off", type=Path, help="Compare the patched peer-off trial with its full-window build 8 control")
    args = parser.parse_args()
    sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "model-bench"))
    import replay

    if changed := replay.check_pins():
        sys.exit(f"Historical fixtures changed: {changed}")
    cases = list(replay.cases(replay.default_paths()))
    ids = {case["id"] for case in cases}
    off_build, off = read_trial(args.off_trial, "off", ids)
    on_build, on = read_trial(args.on_trial, "on", ids)
    if off_build != on_build:
        sys.exit("The peer settings used different driver builds")
    writer = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
    current = read_current_stock(args.current_stock) if args.current_stock else None
    groups = {"current_stock": current} if current is not None else {}
    groups.update(off=off, on=on)
    for setting, small, expanded, patched in (("on", args.on_trial, args.large_window_on, args.pr294_on),
                                              ("off", args.off_trial, args.large_window_off, args.pr294_off)):
        if expanded is None:
            if patched:
                parser.error(f"--pr294-{setting} requires --large-window-{setting}")
            continue
        verify_window_change(small, expanded, setting)
        large_build, large = read_trial(expanded, setting, ids)
        if large_build[1] != on_build[1]:
            sys.exit(f"The two peer-{setting} boots used different modules")
        groups[f"{setting}_16g"] = large
        if patched:
            verify_window_change(expanded, patched, setting, first_bytes=16 << 30)
            patched_build, patched_cases = read_trial(patched, setting, ids)
            verify_pr294_inputs(large_build, patched_build, large, patched_cases)
            groups[f"pr294_{setting}"] = patched_cases
    if args.large_window_stock:
        groups["stock_16g"] = read_current_stock(args.large_window_stock, large_window=True)
        stock_kernel = json.loads((args.large_window_stock / "bindings.json").read_text())["kernel"]
        if stock_kernel != json.loads((args.off_trial / "bindings.json").read_text())["kernel"]:
            sys.exit("Stock and replacement comparisons require the same guest kernel")
    archive = "archived_stock" if current is not None else "stock"
    columns = ("status", "tokens", "tokens_per_second", f"run_output_vs_{archive}")
    peers = [name for name in groups if name != "current_stock"]
    extra = [f"{name}_output_vs_current_stock" for name in peers] if current is not None else []
    matched = [(name, "stock_16g") for name in ("on_16g", "off_16g") if name in groups and "stock_16g" in groups]
    matched.extend((f"pr294_{mode}", f"{mode}_16g") for mode in ("on", "off") if f"pr294_{mode}" in groups)
    extra.extend(f"{left}_output_vs_{right}" for left, right in matched)
    writer.writerow(["case", "phase", f"{archive}_tokens", f"{archive}_tokens_per_second",
                     *(f"{setting}_{name}" for setting in groups for name in columns), *extra])
    for case in cases:
        key = case["id"]
        stock = case["stock"]["results"] if case["suite"] == "deepseek-native" else case["stock"]
        results = [records[key] for records in groups.values()]
        observed_settings = [(r["status"], *observed(r, stock)) for r in results]
        comparisons = [same_run_output(groups[name][key], current[key]) for name in peers] if current is not None else []
        comparisons.extend(same_run_output(groups[left][key], groups[right][key]) for left, right in matched)
        for phase, (count, rate) in points(stock).items():
            row = [key, phase, count, round(rate, 6)]
            for status, metrics, comparison in observed_settings:
                measured_count, measured_rate = metrics.get(phase, (None, None))
                row.extend([status, measured_count, round(measured_rate, 6) if measured_rate is not None else None, comparison])
            writer.writerow([*row, *comparisons])
