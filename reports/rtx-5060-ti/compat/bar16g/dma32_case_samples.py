"""Join passive low-address memory samples to VM104's recorded benchmark attempts."""
from datetime import datetime
import hashlib
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "reference"))
from gb206_model_comparison import CARDS, completed_family, stock_identity
from dma32_sampling import STOCK_UNIT, full_window_model_unit


def lowest_sample(samples, start, end, page_bytes):
    inside = [row for row in samples if start <= row["unix_us"] <= end]
    if not inside:
        return {"samples": 0}
    row = min(inside, key=lambda item: item["dma32_pages"]["free"])
    zone = row["dma32_pages"]
    kib = page_bytes // 1024
    return dict(samples=len(inside), lowest_free_sample=dict(
        unix_us=row["unix_us"], zone_free_KiB=zone["free"] * kib, zone_min_KiB=zone["min"] * kib,
        zone_managed_KiB=zone["managed"] * kib,
        zone_anon_KiB=(zone["nr_zone_active_anon"] + zone["nr_zone_inactive_anon"]) * kib,
        zone_file_KiB=(zone["nr_zone_active_file"] + zone["nr_zone_inactive_file"]) * kib,
        guest_available_KiB=row["guest_kib"]["MemAvailable"],
        service_anon_bytes=row["service_bytes"]["anon"], service_file_bytes=row["service_bytes"]["file"]))


def decode_activity(rows, start, end):
    before = next((r for r in reversed(rows) if r["unix_us"] <= start), None)
    after = next((r for r in rows if r["unix_us"] >= end), None)
    if not before or not after or "service_activity_us" not in before or "service_activity_us" not in after:
        return None
    old, new = before["service_activity_us"], after["service_activity_us"]
    if old.keys() != new.keys() or any(new[k] < old[k] for k in old):
        raise ValueError("Cgroup activity counter changed identity during generation")
    return dict(sample_lead_us=start - before["unix_us"], sample_tail_us=after["unix_us"] - end,
                sample_span_us=after["unix_us"] - before["unix_us"], cgroup_delta_us={k: new[k] - old[k] for k in old})


def summarize(trial, family):
    suite = trial / "models" / family
    data = json.loads((suite / "summary.json").read_text())
    if trial.name == "restored-stock-bar16g":
        kernel, driver = stock_identity(trial, large_window=True)
        if data["kernel"] != kernel or data["expected_gpu_order"] != ",".join(CARDS):
            raise ValueError("Stock model kernel or ordered GPU pair differs")
        boot = (trial / "private/boot-id").read_text().strip()
        unit, sample_file = STOCK_UNIT, "model-memory-samples.jsonl"
    else:
        tag, setting, boot = trial.name.split("-", 2)
        receipt = dict(line.split("=", 1) for line in (trial / "result.txt").read_text().splitlines() if "=" in line)
        unit, sample_file = f"nvdriver-{family}-{trial.name}", f"{family}-memory-samples.jsonl"
        if not full_window_model_unit(unit, boot) or setting != receipt["setting"]:
            raise ValueError("Expected the measured peer setting from a full-window trial")
        driver = f"{tag}-{setting}-{receipt['module']}"
    completed_family(data, family, driver)
    raw = (trial / "private" / sample_file).read_bytes()
    header, *rows = (json.loads(line) for line in raw.splitlines())
    if (header["unit"] != unit or header["boot"] != boot or
            header["page_bytes"] != 4096 or header["period_seconds"] != 5 or not rows or
            any(left["unix_us"] >= right["unix_us"] for left, right in zip(rows, rows[1:]))):
        raise ValueError("Sample identity, page size, period, or timestamps differ")
    cases = {}
    for case in data["cases"]:
        command = json.loads((suite / case["id"] / "command.json").read_text())
        start = round(datetime.fromisoformat(command["utc_started"]).timestamp() * 1e6)
        end = start + round(case["elapsed_seconds"] * 1e6)
        cases[case["id"]] = dict(outcome=case["status"], **lowest_sample(rows, start, end, header["page_bytes"]))
        measured = case.get("measured")
        if "service_activity_us" in rows[0] and isinstance(measured, dict) and "decode_ms" in measured:
            finish = (suite / case["id"] / "protocol.txt").stat().st_mtime_ns // 1000
            bracket = decode_activity(rows, finish - round(measured["decode_ms"] * 1000), finish)
            if bracket is not None:
                cases[case["id"]]["activity_around_decode"] = bracket
    result = dict(driver=data["driver"], family=family, sample_period_seconds=header["period_seconds"],
                input_sha256=hashlib.sha256(raw).hexdigest(), total_samples=len(rows), cases=cases,
                scope="Each case reports the observed sample with least DMA32 memory free. Sampling can miss brief drops. Zone totals cover the guest. Per-service resident charges cover all zones and do not identify the owner of any DMA32 page.")
    if "service_activity_us" in rows[0]:
        result["decode_activity_scope"] = ("The final protocol write and the engine's generation duration estimate the decode interval. "
                                           "The counters span the nearest samples on either side. Lead and tail give the extra time included. "
                                           "CPU usage sums all workload threads. Pressure totals measure time with some or all runnable tasks stalled on CPU or I/O.")
    return result


if __name__ == "__main__":
    if len(sys.argv) != 3 or sys.argv[2] not in ("qwen", "deepseek"):
        sys.exit("Pass a completed full-window trial and qwen or deepseek")
    print(json.dumps(summarize(Path(sys.argv[1]), sys.argv[2]), indent=2))
