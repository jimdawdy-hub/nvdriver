#!/usr/bin/env python3
"""Test the R615 preload recorder on synthetic descriptors backed by /dev/null."""
import ctypes
import errno
import json
import os
from pathlib import Path
import struct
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
# Independently observed in R615's g_RsResourceDescList.
ALLOC = {0x3E: 128, 0x40: 128, 0x79: 24, 0x80: 56, 0xDE: 8, 0x2080: 4,
         0x2081: 4, 0x50A0: 128, 0x83DE: 12, 0x9067: 12, 0x90F1: 56,
         0xA06C: 28, 0xC661: 2, 0xC96F: 376, 0xCAB5: 8, 0xCB33: 4, 0xCEC0: 16}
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


def workload(with_alloc):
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
    if with_alloc:
        for size in (32, 48):
            outer = ctypes.create_string_buffer(size)
            for klass, ptr, length, flags in alloc_requests(ctypes.addressof(buf), size):
                struct.pack_into("<IQ", outer, 12, klass, ptr)
                if size == 48:
                    struct.pack_into("<II", outer, 32, length, flags)
                else:
                    struct.pack_into("<I", outer, 24, length)
                assert ioctl(RM_FD, 0xC000462B | size << 16, outer) == -1


def alloc_requests(ptr, size):
    yield from ((klass, ptr, 0, 0) for klass in ALLOC)
    yield 0xFFFFFFFF, ptr, 0, 0    # Unrecognized class
    yield 0x80, 0, 0, 0            # Optional, no parameters supplied
    yield 0xFFFFFFFF, ptr, 7, 0    # Explicit byte count
    if size == 48:
        yield 0x80, ptr, 0, 1      # FINN serialized, different representation


def test(helper, with_alloc):
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        source = tmp / "fds.c"
        source.write_text(SYNTHETIC_FDS)
        fds = tmp / "fds.so"
        subprocess.run(["cc", "-shared", "-fPIC", "-o", fds, source, "-ldl"], check=True)
        log = tmp / "capture.jsonl"
        env = dict(os.environ, LD_PRELOAD=f"{helper.resolve()}:{fds}", NV_CAPTURE_OUT=str(log))
        args = ["--alloc"] if with_alloc else []
        subprocess.run([sys.executable, __file__, "--workload", *args], env=env, check=True)
        rows = [json.loads(line) for line in log.read_text().splitlines()]
        expected = [*UVM.items(), (0x30000002, 0), (0x7F, 0), (0xC010462A, 0),
                    (0xC90046C8, 0x900)]
        for row, (request, size) in zip(rows, expected):
            assert int(row["request"], 16) == request
            for field in ("in", "out"):
                data = bytes.fromhex(row[field])
                assert len(data) == size, (hex(request), field, len(data), size)
                assert data == bytes(i % 251 for i in range(size)), (hex(request), field)
            assert "pin" not in row and "pout" not in row
            assert row["rc"] == -1 and row["errno"] == errno.ENOTTY
        expected_alloc = []
        if with_alloc:
            for size in (32, 48):
                for klass, ptr, length, flags in alloc_requests(1, size):
                    n = length or (ALLOC.get(klass, 0) if ptr and not flags else 0)
                    expected_alloc.append((size, n))
        rest = rows[len(expected):]
        assert len(rows) == len(expected) + len(expected_alloc), len(rows)
        for row, (size, n) in zip(rest, expected_alloc):
            assert int(row["request"], 16) == 0xC000462B | size << 16
            assert len(bytes.fromhex(row["in"])) == size
            for field in ("pin", "pout"):
                if n:
                    assert field in row, (row["seq"], field, n)
                    assert bytes.fromhex(row[field]) == bytes(i % 251 for i in range(n))
                else:
                    assert field not in row
        if with_alloc:
            print(f"Verified {len(ALLOC)} implicit RM classes using both R615 allocation forms.")
        print(f"Verified {len(UVM)} R615 UVM layouts, 3 zero-length requests and the full RM card-info array.")


if __name__ == "__main__":
    if sys.argv[1] == "--workload":
        workload("--alloc" in sys.argv[2:])
    else:
        test(Path(sys.argv[1]), "--alloc" in sys.argv[2:])
