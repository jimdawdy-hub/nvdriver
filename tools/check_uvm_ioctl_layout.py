#!/usr/bin/env python3
"""Structure layouts of the /dev/nvidia-uvm ioctl interface, computed by the C compiler
from tagged open-source nvidia-uvm headers (evidence class [S]).

Reads the routing table of uvm.c (UVM_ROUTE_CMD_* lines of uvm_ioctl), compiles a
program that prints the size of every parameter structure, the offset of its rmStatus
and, for the commands the libcuda workload issues, the offset and size of every field.
Writes target/uvm/ioctl-layout.txt, which `uvm::ioctl` is tested against.

Two source trees are compiled and must agree: the reference tree of the analysis and, when
present, the tree the loaded module was built from (/usr/src/nvidia-srv-580.178.04).
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
REFERENCE = Path("/home/geodd/nvidia-driver/analysis-580.178.04/reference/"
                 "open-gpu-kernel-modules-580.178.04/kernel-open")
INSTALLED = Path("/usr/src/nvidia-srv-580.178.04")
FIELDS = {
    "UVM_INITIALIZE": ("flags", "rmStatus"),
    "UVM_MM_INITIALIZE": ("uvmFd", "rmStatus"),
    "UVM_PAGEABLE_MEM_ACCESS": ("pageableMemAccess", "rmStatus"),
    "UVM_REGISTER_GPU": ("gpu_uuid", "numaEnabled", "numaNodeId", "rmCtrlFd", "hClient",
                         "hSmcPartRef", "rmStatus"),
    "UVM_UNREGISTER_GPU": ("gpu_uuid", "rmStatus"),
    "UVM_CREATE_RANGE_GROUP": ("rangeGroupId", "rmStatus"),
    "UVM_DESTROY_RANGE_GROUP": ("rangeGroupId", "rmStatus"),
    "UVM_SET_RANGE_GROUP": ("rangeGroupId", "requestedBase", "length", "rmStatus"),
    "UVM_PREVENT_MIGRATION_RANGE_GROUPS": ("rangeGroupIds", "numGroupIds", "rmStatus"),
    "UVM_ALLOW_MIGRATION_RANGE_GROUPS": ("rangeGroupIds", "numGroupIds", "rmStatus"),
    "UVM_MIGRATE_RANGE_GROUP": ("rangeGroupId", "destinationUuid", "rmStatus"),
    "UVM_SET_PREFERRED_LOCATION": ("requestedBase", "length", "preferredLocation",
                                   "preferredCpuNumaNode", "rmStatus"),
    "UVM_UNSET_PREFERRED_LOCATION": ("requestedBase", "length", "rmStatus"),
    "UVM_SET_ACCESSED_BY": ("requestedBase", "length", "accessedByUuid", "rmStatus"),
    "UVM_UNSET_ACCESSED_BY": ("requestedBase", "length", "accessedByUuid", "rmStatus"),
    "UVM_ENABLE_READ_DUPLICATION": ("requestedBase", "length", "rmStatus"),
    "UVM_DISABLE_READ_DUPLICATION": ("requestedBase", "length", "rmStatus"),
    "UVM_MIGRATE": ("base", "length", "destinationUuid", "flags", "semaphoreAddress",
                    "semaphorePayload", "cpuNumaNode", "userSpaceStart", "userSpaceLength",
                    "rmStatus"),
    "UVM_DISCARD": ("base", "length", "flags", "rmStatus"),
    "UVM_PAGEABLE_MEM_ACCESS_ON_GPU": ("gpu_uuid", "pageableMemAccess", "rmStatus"),
    "UVM_ENABLE_PEER_ACCESS": ("gpuUuidA", "gpuUuidB", "rmStatus"),
    "UVM_DISABLE_PEER_ACCESS": ("gpuUuidA", "gpuUuidB", "rmStatus"),
    "UVM_REGISTER_GPU_VASPACE": ("gpuUuid", "rmCtrlFd", "hClient", "hVaSpace", "rmStatus"),
    "UVM_UNREGISTER_GPU_VASPACE": ("gpuUuid", "rmStatus"),
    "UVM_REGISTER_CHANNEL": ("gpuUuid", "rmCtrlFd", "hClient", "hChannel", "base", "length",
                             "rmStatus"),
    "UVM_UNREGISTER_CHANNEL": ("gpuUuid", "hClient", "hChannel", "rmStatus"),
    "UVM_CREATE_EXTERNAL_RANGE": ("base", "length", "rmStatus"),
    "UVM_MAP_EXTERNAL_ALLOCATION": ("base", "length", "offset", "perGpuAttributes",
                                    "gpuAttributesCount", "rmCtrlFd", "hClient", "hMemory",
                                    "rmStatus"),
    "UVM_FREE": ("base", "length", "rmStatus"),
    "UVM_MAP_DYNAMIC_PARALLELISM_REGION": ("base", "length", "gpuUuid", "rmStatus"),
    "UVM_ALLOC_SEMAPHORE_POOL": ("base", "length", "perGpuAttributes", "gpuAttributesCount",
                                 "rmStatus"),
    "UVM_VALIDATE_VA_RANGE": ("base", "length", "rmStatus"),
}
ATTRIBUTES = ("gpuUuid", "gpuMappingType", "gpuCachingType", "gpuFormatType", "gpuElementBits",
              "gpuCompressionType")


def routes(uvm_c):
    """(name, init check, heap-allocated block) in the order of uvm_ioctl."""
    found = re.findall(r"UVM_ROUTE_CMD_(STACK|ALLOC)_(NO_INIT|INIT)_CHECK\((UVM_[A-Z0-9_]+),",
                       uvm_c)
    return [(name, check == "INIT", storage == "ALLOC") for storage, check, name in found]


def layout(uvm, include, abi="580"):
    table = routes((uvm / "uvm.c").read_text())
    expected = 45 if abi == "580" else 42
    assert len(table) == expected, (abi, len(table), expected)
    fields = dict(FIELDS)
    if abi != "580":
        fields["UVM_FREE"] = ("base", "rmStatus")
        fields["UVM_UNREGISTER_CHANNEL"] = ("hClient", "hChannel", "rmStatus")
        fields["UVM_IS_DMA_BUF_IMPORT_SUPPORTED"] = ("dmaBufImportSupported", "rmStatus")
    program = ['#include <stdio.h>', '#include <stddef.h>', '#include "uvm_linux_ioctl.h"',
               'int main(void) {']
    for name, check, heap in table:
        program.append(
            f'printf("ioctl %x {name} %zx %zx {int(check)} {int(heap)}\\n", (unsigned){name}, '
            f'sizeof({name}_PARAMS), offsetof({name}_PARAMS, rmStatus));')
        for field in fields.get(name, ()):
            program.append(
                f'printf("field {name} {field} %zx %zx\\n", offsetof({name}_PARAMS, {field}), '
                f'sizeof((({name}_PARAMS *)0)->{field}));')
    program.append('printf("attributes %zx\\n", sizeof(UvmGpuMappingAttributes));')
    for field in ATTRIBUTES:
        program.append(
            f'printf("attribute {field} %zx %zx\\n", offsetof(UvmGpuMappingAttributes, {field}), '
            f'sizeof(((UvmGpuMappingAttributes *)0)->{field}));')
    program += ['printf("constant UVM_DEINITIALIZE %x\\n", (unsigned)UVM_DEINITIALIZE);',
                'printf("constant UVM_MAX_GPUS %x\\n", (unsigned)UVM_MAX_GPUS);',
                'printf("constant UVM_INIT_FLAGS_MASK %llx\\n", '
                '(unsigned long long)UVM_INIT_FLAGS_MASK);',
                'return 0; }']
    with tempfile.TemporaryDirectory() as directory:
        source = Path(directory) / "layout.c"
        source.write_text("\n".join(program))
        binary = Path(directory) / "layout"
        subprocess.run(["gcc", f"-I{uvm}", f"-I{include}", str(source), "-o", str(binary)],
                       check=True)
        return subprocess.run([str(binary)], check=True, capture_output=True, text=True).stdout


def main():
    parser = argparse.ArgumentParser(description="Compile the public UVM userspace ioctl layout")
    parser.add_argument("--kernel-open", type=Path, help="kernel-open directory of the tagged NVIDIA source")
    parser.add_argument("--abi", choices=["580", "615", "620"], default="580")
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    if args.abi != "580" and args.kernel_open is None:
        parser.error("--kernel-open must identify the source of the selected release")
    reference = args.kernel_open or REFERENCE
    text = layout(reference / "nvidia-uvm", reference / "common/inc", args.abi)
    trees = [str(reference) if args.kernel_open else "reference"]
    if not args.kernel_open and INSTALLED.exists():
        assert layout(INSTALLED / "nvidia-uvm", INSTALLED / "common/inc") == text, \
            "the installed and the reference source disagree"
        trees.append("installed")
    text = ("# /dev/nvidia-uvm ioctl layouts from the public source; see "
            "tools/check_uvm_ioctl_layout.py\n" + text)
    name = "ioctl-layout.txt" if args.abi == "580" else f"ioctl-layout-{args.abi}.txt"
    target = ROOT / "target/uvm" / name
    target.parent.mkdir(parents=True, exist_ok=True)
    if args.check:
        assert target.read_text() == text, "layout record differs from the checked copy"
    else:
        target.write_text(text)
    print(json.dumps(dict(record=str(target.relative_to(ROOT)), trees=trees,
                          sha256=hashlib.sha256(text.encode()).hexdigest(),
                          ioctls=text.count("\nioctl "), fields=text.count("\nfield "))))


if __name__ == "__main__":
    main()
