"""Associate Linux low-address page-allocation warnings with timed model attempts."""
from datetime import datetime
import json
import os
from pathlib import Path
import re
import sys


def allocation_events(records, attempts, page_size):
    result = []
    active = None
    for record in records:
        at = int(record["__REALTIME_TIMESTAMP"])
        msg = record.get("MESSAGE", "")
        if not isinstance(msg, str):
            continue
        if "page allocation failure:" in msg:
            active = None
            if re.match(r"basalt(?:-bench)?: page allocation failure: order:0,.*GFP_DMA32", msg):
                case = next((key for key, start, end in attempts if start <= at <= end), None)
                if case is not None:
                    active = dict(case=case, unix_microseconds=at, replacement_page_table_allocator=False,
                                  external_mapping=False, node0_dma32_kib=None, global_free_kib=None)
                    result.append(active)
            continue
        if active is None or at - active["unix_microseconds"] > 1000000:
            continue
        if "nv_rs_uvm_alloc_pt_page_for_dev" in msg:
            active["replacement_page_table_allocator"] = True
        if "map_external" in msg and "[nvidia_rs]" in msg:
            active["external_mapping"] = True
        if msg.startswith("Node 0 DMA32 free:"):
            active["node0_dma32_kib"] = {k: int(n) for k, n in re.findall(r"\b(free|boost|min|low|high):(\d+)kB", msg)}
        if free := re.search(r"(?:^|\n)\s*free:(\d+) free_pcp:", msg):
            active["global_free_kib"] = int(free[1]) * page_size // 1024
    return result


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("Pass a completed model suite and pipe the kernel journal in JSON-lines format on stdin")
    folder = Path(sys.argv[1])
    data = json.loads((folder / "summary.json").read_text())
    attempts = []
    for case in data["cases"]:
        command = json.loads((folder / case["id"] / "command.json").read_text())
        start = round(datetime.fromisoformat(command["utc_started"]).timestamp() * 1e6)
        attempts.append((case["id"], start, start + round(case["elapsed_seconds"] * 1e6)))
    page_size = os.sysconf("SC_PAGE_SIZE")
    events = allocation_events((json.loads(line) for line in sys.stdin if line.strip()), attempts, page_size)
    print(json.dumps(dict(driver=data["driver"], base_page_bytes=page_size, attempts=len(attempts),
                          case_status={r["id"]: r["status"] for r in data["cases"]}, warnings=events), indent=2))
