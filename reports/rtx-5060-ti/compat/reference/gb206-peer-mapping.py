"""Summarize R615 UVM_MAP_EXTERNAL_ALLOCATION calls in one saved ioctl recording."""
from collections import Counter
import json
import struct
import sys


def summarize(records):
    mappings = Counter()
    errors = Counter()
    for line in records:
        if not line.strip():
            continue
        record = json.loads(line)
        if record["dev"] not in ("/dev/nvidia-uvm", "/dev/nvidia-rs-uvm") or record["request"] != "0x21":
            continue
        if record["rc"] < 0:
            errors[int(record["errno"])] += 1
            continue
        before = bytes.fromhex(record["in"])
        after = bytes.fromhex(record["out"])
        # R615 uvm_ioctl.h gives length at 8 and rmStatus at 0x242c in this 0x2430-byte structure.
        if len(before) != 0x2430 or len(after) != 0x2430:
            raise ValueError("Incomplete R615 mapping record")
        length, = struct.unpack_from("<Q", before, 8)
        status, = struct.unpack_from("<I", after, 0x242c)
        mappings[length, status] += 1
    return {
        "mappings": [{"length_bytes": length, "rm_status": hex(status), "count": count}
                     for (length, status), count in sorted(mappings.items())],
        "syscall_errors": [{"errno": errno, "count": count} for errno, count in sorted(errors.items())],
    }


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("Usage: python3 gb206-peer-mapping.py RECORDING.jsonl")
    try:
        with open(sys.argv[1], encoding="utf-8") as records:
            print(json.dumps(summarize(records), indent=2))
    except (OSError, ValueError, TypeError, KeyError):
        sys.exit("Could not decode the complete R615 recording.")
