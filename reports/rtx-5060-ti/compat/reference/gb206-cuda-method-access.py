"""Compare the export metadata for the 66 commands in the stock CUDA fixture.

Pass the driver worktree, the R615 and R620 kernel objects, and the two NVIDIA
open-gpu-kernel-modules Git checkouts, in that order. Uses GNU objdump.
"""
import argparse
import hashlib
import os
import re
import struct
import subprocess
from pathlib import Path


CE_SHIM = 0x20802A0C
AUTH_BITS = 0x4 | 0x8 | 0x20 | 0x80


def dump(*args):
    return subprocess.check_output(args, text=True).splitlines()


def compiled_rows(obj, commands):
    sections = (line.split() for line in dump("objdump", "-h", obj))
    section = next(row for row in sections if len(row) >= 6 and row[1] == ".rodata")
    origin = int(section[5], 16) - int(section[3], 16)
    rows = {}
    prefix = "__nvoc_exported_method_def_"
    with obj.open("rb") as binary:
        for symbol in dump("objdump", "-t", obj):
            if " " + prefix not in symbol:
                continue
            at, _, _, section_name, length, name = symbol.split()
            assert section_name == ".rodata" and int(length, 16) % 40 == 0
            binary.seek(origin + int(at, 16))
            data = binary.read(int(length, 16))
            assert len(data) == int(length, 16)
            for offset in range(0, len(data), 40):
                flags, rights, command, size = struct.unpack_from("<IIII", data, offset + 8)
                if command in commands:
                    assert command not in rows, "ambiguous exported method"
                    rows[command] = (flags, rights, size, name.removeprefix(prefix))
    return rows


def check_source(repo, tag, extracted=None):
    def source(path):
        if extracted is not None:
            entry = subprocess.check_output(["git", "-C", repo, "ls-tree", "-r", tag, "--", path],
                                            text=True, env=dict(os.environ, GIT_NO_LAZY_FETCH="1"))
            file = extracted / path
            assert entry.split()[2] == dump("git", "hash-object", file)[0]
            return file.read_text()
        return subprocess.check_output(
            ["git", "-C", repo, "show", f"{tag}:{path}"], text=True,
            env=dict(os.environ, GIT_NO_LAZY_FETCH="1"))

    generated = source("src/nvidia/generated/g_subdevice_nvoc.c")
    record = re.search(
        r"/\*flags=\*/\s*0x149u,\s*/\*accessRight=\*/\s*0x0u,\s*"
        r"/\*methodId=\*/\s*0x20802a0cu,\s*/\*paramSize=\*/\s*"
        r"sizeof\(NV2080_CTRL_CE_GET_LCE_SHIM_INFO_PARAMS\)", generated)
    assert record, f"unexpected generated CE shim export in {tag}"
    header = source("src/common/sdk/nvidia/inc/ctrl/ctrl2080/ctrl2080ce.h")
    fields = re.search(r"typedef struct NV2080_CTRL_CE_GET_LCE_SHIM_INFO_PARAMS \{([^}]+)\}", header)
    assert fields and fields[1].split() == [
        "NvU32", "ceEngineType;", "NvU32", "shimInstance;", "NvU32", "shimLocalLceIdx;"]
    policy = source("src/nvidia/inc/kernel/rmapi/control.h")
    for name, value in (("PRIVILEGED", 4), ("NON_PRIVILEGED", 8),
                        ("PRIVILEGED_IF_RS_ACCESS_DISABLED", 32), ("INTERNAL", 128)):
        match = re.search(rf"^#define RMCTRL_FLAGS_{name}\s+(0x\w+)", policy, re.M)
        assert match and int(match[1], 16) == value


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("driver", "obj615", "obj620", "src615", "src620"):
        parser.add_argument(name, type=Path)
    parser.add_argument("--source620-files", type=Path, help="unpacked files for a sparse R620 checkout")
    args = parser.parse_args()
    counts = {}
    for row in (args.driver / "captures/golden/controls-r615-gb206.tsv").read_text().splitlines():
        if not row.startswith("#"):
            raw_id, _, _, samples = row.split("\t")
            command = int(raw_id, 16)
            counts[command] = counts.get(command, 0) + int(samples)
    assert len(counts) == 66 and sum(counts.values()) == 169
    legacy = {}
    table = (args.driver / "src/nvidia/src/rmapi/control_table.rs").read_text()
    for fields in re.findall(r"^\s+m\(([^)]+)\),$", table, re.M):
        _, command, flags, rights, size, _ = (int(field, 0) for field in fields.split(","))
        if command in counts:
            assert command not in legacy
            legacy[command] = (flags, rights, size)
    releases = []
    print("Stock workload with 169 RM_CONTROL requests covering 66 command IDs")
    for tag, obj, repo in (("615.71.09", args.obj615, args.src615), ("620.73.04", args.obj620, args.src620)):
        check_source(repo, tag, args.source620_files if tag == "620.73.04" else None)
        rows = compiled_rows(obj, counts)
        assert rows[CE_SHIM] == (0x149, 0, 12, "Subdevice")
        with obj.open("rb") as binary:
            checksum = hashlib.file_digest(binary, "sha256").hexdigest()
        print(f"{tag} kernel object SHA-256 {checksum}; "
              f"{len(rows)} host exports; generated CE shim entry and public header verified")
        releases.append(rows)
    first, second = releases
    assert first.keys() == second.keys() and first.keys() <= legacy.keys()
    for command in first:
        assert first[command][3] == second[command][3]
    print("command\tstock calls\tclass\tflags/rights/bytes R580\tR615\tR620")
    for command, count in sorted(counts.items()):
        def cell(rows):
            if command not in rows:
                return "absent"
            flags, rights, size = rows[command][:3]
            return f"{flags:#x}/{rights:#x}/{size}"
        print(f"{command:#010x}\t{count}\t{first[command][3] if command in first else '-'}"
              f"\t{cell(legacy)}\t{cell(first)}\t{cell(second)}")
    for tag, rows in (("R615", first), ("R620", second)):
        changes = [cmd for cmd in rows if ((rows[cmd][0] ^ legacy[cmd][0]) & AUTH_BITS)
                   or rows[cmd][1] != legacy[cmd][1]]
        assert changes == [CE_SHIM]
        print(f"{tag} vs R580: {len(rows)} comparable host exports; {len(changes)} change in "
              f"access flags or required rights, {CE_SHIM:#x}. All corresponding required rights match.")
    print("Absent denotes no matching method in that host export table; its access classification is unknown here.")


if __name__ == "__main__":
    main()
