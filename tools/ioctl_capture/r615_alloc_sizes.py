#!/usr/bin/env python3
"""Print C cases from g_RsResourceDescList in an x86-64 615.71.09 nvidia.ko.

Only the implicitly sized classes seen in the native CUDA run are selected.
The release's src/nvidia/src/kernel/rmapi/resource_desc.h defines the 56-byte
RS_RESOURCE_DESC layout. Its externalClassId and allocParamSize are at 0 and 16.
RsResInfoGetResourceList exports this array; rmapiGetClassAllocParamSize uses it.
"""
from pathlib import Path
import struct
import subprocess
import sys

OBSERVED = {0x3E, 0x40, 0x79, 0x80, 0xDE, 0x2080, 0x2081, 0x50A0, 0x83DE,
            0x9067, 0x90F1, 0xA06C, 0xC661, 0xC96F, 0xCAB5, 0xCB33, 0xCEC0}
ROW = struct.Struct("<I12xI36x")


def output(*cmd):
    return subprocess.check_output(cmd, text=True)


def table(module):
    if output("modinfo", "-F", "version", module).strip() != "615.71.09" or \
            output("modinfo", "-F", "name", module).strip() != "nvidia":
        raise ValueError("An x86-64 stock 615.71.09 nvidia.ko is required")
    symbols = output("objdump", "-tw", module)
    if "file format elf64-x86-64" not in symbols:
        raise ValueError("Unsupported RM module architecture")
    symbol, = (row.split() for row in symbols.splitlines() if row.endswith(" g_RsResourceDescList"))
    address, section, length = int(symbol[0], 16), symbol[-3], int(symbol[-2], 16)
    sections = (row.split() for row in output("objdump", "-h", module).splitlines())
    entry, = (fields for fields in sections if len(fields) > 5 and fields[1] == section)
    section_size, vma, file_offset = (int(entry[i], 16) for i in (2, 3, 5))
    offset = address - vma
    if offset < 0 or length == 0 or length % ROW.size or offset + length > section_size:
        raise ValueError("Invalid R615 resource descriptor table bounds")
    with module.open("rb") as fp:
        fp.seek(file_offset + offset)
        data = fp.read(length)
    if len(data) != length:
        raise ValueError("Incomplete R615 resource descriptor table")
    sizes = {}
    for klass, size in ROW.iter_unpack(data):
        if klass in OBSERVED:
            if klass in sizes or not 0 < size <= 65536:
                raise ValueError(f"Invalid entry for observed class {klass:#x}")
            sizes[klass] = size
    if sizes.keys() != OBSERVED:
        raise ValueError(f"Missing observed RM classes: {OBSERVED - sizes.keys()}")
    return sizes


if __name__ == "__main__":
    for klass, size in sorted(table(Path(sys.argv[1])).items()):
        print(f"case {klass:#x}: return {size};")
