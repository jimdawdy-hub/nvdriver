"""Read size+method metadata for CUDA discovery from the published ELF objects."""
import re
import struct
import subprocess
import sys
from pathlib import Path

COMMANDS = {
    0x20800102, 0x20800110, 0x2080012f, 0x2080019f, 0x208001a3,
    0x2080121b, 0x20801228, 0x20803002,
}

def exported_methods(obj):
    table = "__nvoc_exported_method_def_Subdevice"
    sym = next(line.split() for line in subprocess.check_output(
        ["objdump", "-t", obj], text=True).splitlines() if line.endswith(" "+table))
    section = next(line.split() for line in subprocess.check_output(
        ["objdump", "-h", obj], text=True).splitlines() if re.match(r"^\s*\d+\s+\.rodata\s", line))
    assert sym[3] == section[1] == ".rodata"
    at = int(section[5], 16) + int(sym[0], 16) - int(section[3], 16)
    size = int(sym[4], 16)
    assert size % 40 == 0
    with Path(obj).open("rb") as f:
        f.seek(at)
        data=f.read(size)
    rows={}
    for offset in range(0,size,40):
        method,length=struct.unpack_from("<II",data,offset+16)
        if method in COMMANDS:
            rows[method]=length
    if rows.keys()!=COMMANDS:
        raise ValueError("Unexpected exported-method table or unsupported release")
    return rows

if __name__ == "__main__":
    for obj in sys.argv[1:]:
        print(Path(obj).name)
        for cmd,size in sorted(exported_methods(obj).items()):
            print(f"{cmd:#010x} {size:5}")
