"""Sample the guest's low-address memory during a specific VM104 benchmark service."""
import json
import os
from pathlib import Path
import re
import sys
import time


def zone_sample(text):
    zone = re.search(r"^Node 0, zone[ \t]+DMA32[ \t]*\n(.*?)(?=^Node \d+, zone|\Z)", text, re.M | re.S)
    keys = {"free", "min", "managed", "nr_zone_active_anon", "nr_zone_inactive_anon",
            "nr_zone_active_file", "nr_zone_inactive_file"}
    if zone:
        values = {key: int(n) for key, n in re.findall(r"^[ \t]*(?:pages )?(\w+)[ \t]+(\d+)[ \t]*$",
                                                       zone[1], re.M) if key in keys or key == "boost"}
        if keys <= values.keys():
            return values
    raise ValueError("Missing node 0 DMA32 zone counters")


def selected(path, fields):
    result = {}
    for line in path.read_text().splitlines():
        key, *rest = line.split()
        if key.rstrip(":") in fields:
            result[key.rstrip(":")] = int(rest[0])
    if result.keys() != fields:
        raise ValueError(f"Missing counters in {path}")
    return result


STOCK_UNIT = "nvdriver-restored-benchmarks-bar16g"


def full_window_model_unit(unit, boot, stock_boot=None):
    if unit == STOCK_UNIT:
        return stock_boot == boot
    return re.fullmatch(r"nvdriver-(qwen|deepseek)-boot[89]bar16g-(off|on)-" + re.escape(boot), unit) is not None


def pressure_totals(raw):
    data = {kind: int(total) for kind, total in re.findall(r"^(some|full)\s+[^\n]*\btotal=(\d+)$", raw, re.M)}
    if data.keys() != {"some", "full"}:
        raise ValueError("Missing cumulative cgroup pressure counters")
    return data


def record(unit, output):
    boot = Path("/proc/sys/kernel/random/boot_id").read_text().strip()
    stock_boot = None
    if unit == STOCK_UNIT:
        stock = Path(__file__).resolve().parents[1] / "restored-stock-bar16g" / "private"
        stock_boot = (stock / "boot-id").read_text().strip()
    if not full_window_model_unit(unit, boot, stock_boot):
        raise ValueError("Expected a full-window model service on the current guest boot")
    group = Path("/sys/fs/cgroup/system.slice") / (unit + ".service")
    if selected(group / "cgroup.events", {"populated"})["populated"] != 1:
        raise ValueError("Benchmark service has no process")
    with output.open("x", buffering=1) as stream:
        print(json.dumps(dict(unit=unit, boot=boot, page_bytes=os.sysconf("SC_PAGE_SIZE"), period_seconds=5)), file=stream)
        while group.exists():
            try:
                if not selected(group / "cgroup.events", {"populated"})["populated"]:
                    break
                sample = dict(unix_us=time.time_ns() // 1000,
                              dma32_pages=zone_sample(Path("/proc/zoneinfo").read_text()),
                              guest_kib=selected(Path("/proc/meminfo"), {"MemFree", "MemAvailable", "Mlocked", "SwapFree"}),
                              vmstat=selected(Path("/proc/vmstat"), {"allocstall_dma32", "pgalloc_dma32", "pgscan_direct",
                                                                    "nr_foll_pin_acquired", "nr_foll_pin_released"}),
                              service_bytes=selected(group / "memory.stat", {"anon", "file"}))
                activity = selected(group / "cpu.stat", {"usage_usec", "throttled_usec"})
                sample["service_activity_us"] = {"cpu_usage": activity["usage_usec"], "cpu_throttled": activity["throttled_usec"]}
                for resource in ("cpu", "io"):
                    for kind, total in pressure_totals((group / (resource + ".pressure")).read_text()).items():
                        sample["service_activity_us"][resource + "_" + kind] = total
            except FileNotFoundError:
                if group.exists():
                    raise
                break
            print(json.dumps(sample), file=stream)
            time.sleep(5)


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit("Pass the live benchmark unit name and a new output file")
    record(sys.argv[1], Path(sys.argv[2]))
