"""Compare the two PR 373 readers to the independent CRC and symbol sections in a built module."""
import hashlib
import importlib.util
import json
from pathlib import Path
import re
import struct
import subprocess
import sys


def version_sections(module):
    table = subprocess.check_output(["readelf", "-SW", module], text=True)
    found = {}
    with module.open("rb") as binary:
        for name, offset, size in re.findall(r"\[\s*\d+\]\s+(__version\w*)\s+\S+\s+[\da-f]+\s+([\da-f]+)\s+([\da-f]+)", table):
            binary.seek(int(offset, 16))
            found[name] = binary.read(int(size, 16))
    names = found["__version_ext_names"].decode("ascii").rstrip("\0").split("\0")
    crcs = [f"0x{value:08x}" for value, in struct.iter_unpack("<I", found["__version_ext_crcs"])]
    reference = dict(zip(names, crcs, strict=True))
    assert len(reference) == len(names)
    return found["__versions"], reference


def compare(directory, modules):
    readers = {}
    for bridge in ("uvm", "modeset"):
        path = directory / f"check_{bridge}_symbol_conformance.py"
        spec = importlib.util.spec_from_file_location(bridge, path)
        reader = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(reader)
        symbol = b"fixture_symbol\0"
        compact = struct.pack("<II", 8 + len(symbol), 0x12345678) + symbol
        assert reader.parse_versions_section(compact) == {"fixture_symbol": "0x12345678"}
        readers[bridge] = reader
    rows = []
    for module in modules:
        section, expected = version_sections(module)
        row = dict(module=module.name, sha256=hashlib.sha256(module.read_bytes()).hexdigest(),
                   expected_symbols=len(expected), section_bytes=len(section), readers={})
        for bridge, reader in readers.items():
            assert reader.read_section_bytes(module, "__versions") == section
            fallback = reader.parse_versions_section(section)
            default = reader.parse_modversions(module)
            row["readers"][bridge] = dict(default_matches=default == expected, fallback_symbols=len(fallback),
                                          fallback_correct=sum(fallback.get(k) == v for k, v in expected.items()))
        rows.append(row)
    return dict(compact_fixture_passed=list(readers), modules=rows)


if __name__ == "__main__":
    print(json.dumps(compare(Path(sys.argv[1]), list(map(Path, sys.argv[2:]))), indent=2))
