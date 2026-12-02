#!/usr/bin/env python3
"""Test the R615 preload recorder on synthetic descriptors backed by /dev/null."""
import ctypes
import errno
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
# R615 x86_64 public ABI. All fifteen were observed in a native CUDA workload.
UVM = {
    0x30000001: 16, 0x4B: 8, 0x27: 8, 0x25: 40, 0x46: 24,
    0x19: 32, 0x1A: 20, 0x1B: 56, 0x1C: 12, 0x49: 24,
    0x21: 0x2430, 0x22: 16, 0x41: 40, 0x44: 0x2420, 0x48: 24,
}
UVM_FD, RM_FD = 240, 241
SYNTHETIC_FDS = r"""
#define _GNU_SOURCE
#include <dlfcn.h>
#include <string.h>
#include <unistd.h>
ssize_t readlink(const char *path, char *buf, size_t n) {
    const char *dev = NULL;
    if (!strcmp(path, "/proc/self/fd/240")) dev = "/dev/nvidia-uvm";
    if (!strcmp(path, "/proc/self/fd/241")) dev = "/dev/nvidiactl";
    if (!dev) {
        ssize_t (*next)(const char *, char *, size_t) = dlsym(RTLD_NEXT, "readlink");
        return next(path, buf, n);
    }
    size_t len = strlen(dev);
    if (len > n) len = n;
    memcpy(buf, dev, len);
    return len;
}
"""


def workload():
    # Both descriptors reach Linux's real /dev/null ioctl handler.
    with open(os.devnull, "rb") as devnull:
        os.dup2(devnull.fileno(), UVM_FD)
        os.dup2(devnull.fileno(), RM_FD)
    ioctl = ctypes.CDLL(None, use_errno=True).ioctl
    ioctl.argtypes = [ctypes.c_int, ctypes.c_ulong, ctypes.c_void_p]
    # Adjacent readable bytes make an over-read visible even when it would not fault.
    buf = (ctypes.c_ubyte * 16384)(*[i % 251 for i in range(16384)])
    for request in [*UVM, 0x30000002, 0x7F, 0xC010462A]:
        assert ioctl(UVM_FD, request, buf) == -1 and ctypes.get_errno() == errno.ENOTTY
    assert ioctl(RM_FD, 0xC90046C8, buf) == -1


def test(helper):
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        source = tmp / "fds.c"
        source.write_text(SYNTHETIC_FDS)
        fds = tmp / "fds.so"
        subprocess.run(["cc", "-shared", "-fPIC", "-o", fds, source, "-ldl"], check=True)
        log = tmp / "capture.jsonl"
        env = dict(os.environ, LD_PRELOAD=f"{helper.resolve()}:{fds}", NV_CAPTURE_OUT=str(log))
        subprocess.run([sys.executable, __file__, "--workload"], env=env, check=True)
        rows = [json.loads(line) for line in log.read_text().splitlines()]
        expected = [*UVM.items(), (0x30000002, 0), (0x7F, 0), (0xC010462A, 0),
                    (0xC90046C8, 0x900)]
        assert len(rows) == len(expected), len(rows)
        for row, (request, size) in zip(rows, expected):
            assert int(row["request"], 16) == request
            for field in ("in", "out"):
                data = bytes.fromhex(row[field])
                assert len(data) == size, (hex(request), field, len(data), size)
                assert data == bytes(i % 251 for i in range(size)), (hex(request), field)
            assert "pin" not in row and "pout" not in row
            assert row["rc"] == -1 and row["errno"] == errno.ENOTTY
        print(f"Verified {len(UVM)} R615 UVM layouts, 3 zero-length requests and the full RM card-info array.")


if __name__ == "__main__":
    if sys.argv[1:] == ["--workload"]:
        workload()
    else:
        test(Path(sys.argv[1]))
