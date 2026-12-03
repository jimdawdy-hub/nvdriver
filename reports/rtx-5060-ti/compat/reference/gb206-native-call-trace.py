"""Check native-hello's opt-in progress output on an early error and a stalled call."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

binary = str(Path(sys.argv[1]).resolve(strict=True))
with tempfile.TemporaryDirectory() as directory:
    shim = str(Path(directory) / "cuda-init.so")
    subprocess.run(["cc", "-shared", "-fPIC", "-x", "c", "-", "-o", shim], check=True, text=True,
                   input='#include <stdlib.h>\n#include <unistd.h>\n'
                         'int cuInit(unsigned f) { if (getenv("TEST_STALLED_INIT")) pause(); return 100; }')
    command = [binary, "unused.cubin", "0000:03:00.0", "123"]
    env = os.environ.copy()
    env.pop("TEST_STALLED_INIT", None)
    env.pop("NVDRIVER_TRACE_CUDA_CALLS", None)
    env.update(LD_PRELOAD=shim, CUDA_VISIBLE_DEVICES="")
    quiet = subprocess.run(command, env=env, capture_output=True, timeout=5)
    assert quiet.returncode == 1 and not quiet.stdout and quiet.stderr == b"cuInit: CUDA status 100\n"
    env["NVDRIVER_TRACE_CUDA_CALLS"] = "1"
    failed = subprocess.run(command, env=env, capture_output=True, timeout=5)
    assert failed.returncode == 1 and not failed.stdout
    assert failed.stderr.splitlines() == [b"CUDA enter cuInit", b"CUDA return cuInit 100",
                                          b"cuInit: CUDA status 100"], failed.stderr
    try:
        subprocess.run(command, env=env | {"TEST_STALLED_INIT": "1"}, capture_output=True, timeout=1)
    except subprocess.TimeoutExpired as stalled:
        assert stalled.stderr == b"CUDA enter cuInit\n", stalled.stderr
    else:
        raise AssertionError("Expected the test shim to wait inside cuInit")
print("Native workload reports the pending CUDA call before a wait and preserves normal output and errors.")
