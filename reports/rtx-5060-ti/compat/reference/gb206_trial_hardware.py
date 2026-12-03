"""Summarize a completed two-card physical trial from its captured observations."""
import argparse
import json
from pathlib import Path
import re
from tempfile import NamedTemporaryFile

COMPLETE_STAGES = {"pair-probes-complete", "pair-probes-complete-qwen-submitted"}


def capture_live(trial, sysfs, boot_id):
    receipt = dict(line.split("=", 1) for line in (trial / "result.txt").read_text().splitlines())
    if (receipt["boot_id"] != boot_id or receipt["exit"] != "0"
            or receipt["stage"] not in COMPLETE_STAGES):
        raise ValueError("Live boot or completed hardware stage differs from the trial")
    params = sysfs / "module/nvidia_rs/parameters"
    settings = "".join(f"{name}={(params / name).read_text().strip()}\n"
                       for name in ("force_p2p", "dyn_bar1_p2p", "gsp_abi", "ga10x_gsp", "driver_version"))
    bar1, dma = {}, []
    for card in ("0000:02:00.0", "0000:03:00.0"):
        dev = sysfs / "bus/pci/devices" / card
        driver = (dev / "driver").resolve(strict=True).name
        start, end, flags = (int(v, 16) for v in (dev / "resource").read_text().splitlines()[1].split())
        if driver != "nvidia_rs" or not flags & 0x200 or end <= start:
            raise ValueError(f"Missing replacement binding or assigned BAR1 on {card}")
        mask = int((dev / "resource1_resize").read_text(), 16)
        bar1[card] = dict(driver=driver, bar1_bytes=end - start + 1, resize_mask_hex=hex(mask),
                          advertised_bar1_bytes=[1 << (bit + 20) for bit in range(mask.bit_length()) if mask & (1 << bit)])
        streaming, coherent = (int((dev / field).read_text()) for field in ("dma_mask_bits", "consistent_dma_mask_bits"))
        dma.append(f"{card} {driver} streaming_bits={streaming} coherent_bits={coherent}\n")
    for name, content in (("nvdriver-module-settings.log", settings), ("nvdriver-bar1.json", json.dumps(bar1, indent=2) + "\n"),
                          ("nvdriver-dma-widths.log", "".join(dma))):
        path = trial / name
        if path.exists():
            if path.read_text().strip() != content.strip():
                raise ValueError(f"Existing {name} differs from the live observations")
            continue
        with NamedTemporaryFile(mode="w", dir=trial, delete=False) as pending:
            pending.write(content)
        tmp = Path(pending.name)
        tmp.chmod(0o644)
        tmp.replace(path)


def peer_directions(log):
    lines = log.splitlines()
    result = {}
    for local, remote in ((0, 1), (1, 0)):
        prefix = f"CUDA{local} -> CUDA{remote} "
        evidence = [line.removeprefix(prefix) for line in lines if line.startswith(prefix)]
        capability = [int(line[-1]) for line in evidence if line in ("reported_peer_access=0", "reported_peer_access=1")]
        if len(capability) != 1:
            raise ValueError(f"Missing or duplicate CUDA capability for {prefix}")
        checks = {"peer_copy_exact=true (262144 bytes)", "kernel_peer_read_exact=true", "kernel_peer_write_exact=true"}
        measured = [line for line in evidence if "_exact=" in line]
        if sorted(measured) != sorted(checks if capability[0] else []):
            raise ValueError(f"Incomplete or conflicting data verification for {prefix}")
        result[f"{local}->{remote}"] = {"can_access": capability[0], "verified_bytes_per_operation": 262144 if measured else None}
    enabled = sum(p["can_access"] for p in result.values())
    if [line for line in lines if line.startswith("peer_probe_exit=")] != [f"peer_probe_exit={(2, 4, 0)[enabled]}"]:
        raise ValueError("Peer probe exit disagrees with its two directional checks")
    return result


def nvml(log):
    rows = re.findall(r"^\s*GPU0\s+X\s+(\w+)[ \t]*$|^\s*GPU1\s+(\w+)\s+X[ \t]*$", log, re.M)
    if len(rows) != 2 or not rows[0][0] or not rows[1][1]:
        raise ValueError("NVML off-diagonal entries are missing")
    return {"0->1": rows[0][0], "1->0": rows[1][1]}


def summarize(trial):
    def read(name):
        return (trial / name).read_text()

    receipt = dict(line.split("=", 1) for line in read("result.txt").splitlines())
    if receipt["exit"] != "0" or receipt["stage"] not in COMPLETE_STAGES:
        raise ValueError("Hardware trial did not complete its probe sequence")
    control_log = read("live-control.log")
    control = json.loads(control_log[control_log.index("{"):])
    if not control["passed"] or control["module_sha256"] != receipt["module"]:
        raise ValueError("Empty-PCI control and measured module do not match")
    binding = json.loads(read("bindings.json"))
    sides = {}
    for name, prefix, gpu_log in (("stock", "stock-", "stock"), ("nvdriver", "", "nvdriver")):
        order = json.loads(read(f"{gpu_log}-cuda-order.log").splitlines()[-1])["cuda_ordinals_in_order"]
        sides[name] = dict(cuda_ordinal_to_pci=order, nvml_read=nvml(read(prefix + "nvml-r.log")),
                           nvml_write=nvml(read(prefix + "nvml-w.log")), cuda_peer=peer_directions(read(prefix + "peer.log")),
                           native_calculations=[])
    opens = {}
    for line in read("run.log").splitlines():
        if line.startswith(("runuser ", "python3 ")) and "/native-hello-gb206 " in line:
            side = "stock" if line.startswith("runuser ") else "nvdriver"
            card, seed = line.split()[-2:]
        elif line.startswith('{"passed":'):
            check = json.loads(line)
            if (not check["passed"] or check["verified_words"] != 64 or not check["context_destroyed"]
                    or check["seed"] != int(seed)):
                raise ValueError(f"Invalid native calculation for {card}")
            sides[side]["native_calculations"].append(dict(pci=card, **check))
        elif line.startswith('{"node":'):
            first_open = json.loads(line)
            if first_open["opened"]:
                opens[first_open["node"].removeprefix("/dev/nvidia-rs-")] = first_open["seconds"]
    order = sides["stock"]["cuda_ordinal_to_pci"]
    expected = {(card, seed) for card in order for seed in (305419896, 2718281828)}
    if len(expected) != 4 or sides["nvdriver"]["cuda_ordinal_to_pci"] != order or set(opens) != set(order):
        raise ValueError("PCI identities differ across the two runs")
    for side in sides.values():
        rows = side["native_calculations"]
        if len(rows) != 4 or {(row["pci"], row["seed"]) for row in rows} != expected:
            raise ValueError("Missing native calculation for a card or seed")
    handoffs = []
    for path in sorted(trial.glob("handoff-*-*.log")):
        [row] = [json.loads(s[7:]) for s in path.read_text().splitlines() if s.startswith("RESULT ")]
        if not row["correct"] or row["bytes"] != 262144 or path.stem != f"handoff-{row['writer']}-{row['route']}":
            raise ValueError(f"Invalid handoff in {path.name}")
        handoffs.append(row)
    expected_routes = {(i, 1-i, "host") for i in (0, 1)}
    for i in (0, 1):
        if sides["nvdriver"]["cuda_peer"][f"{i}->{1-i}"]["can_access"]:
            expected_routes.add((i, 1-i, "peer"))
    if {(r["writer"], r["reader"], r["route"]) for r in handoffs} != expected_routes:
        raise ValueError("Handoff routes disagree with verified CUDA directions")
    sweep = trial / "peer-window"
    if sweep.exists() and (sweep / "peer-window.exit.log").read_text().strip() != "0":
        raise ValueError("Supplemental peer sweep has an incomplete or unexpected exit")
    bandwidth = {}
    for path in sorted([*trial.glob("nvbandwidth-*.json"), *sweep.glob("nvbandwidth-*.json")]):
        run = json.loads(path.read_text())["nvbandwidth"]
        bandwidth[str(path.relative_to(trial))] = dict(exit=int(path.with_suffix(".exit.log").read_text()),
            cases=[{k: t[k] for k in ("name", "status", "bandwidth_matrix") if k in t} for t in run["testcases"]],
            error=run.get("error"))
    return dict(setting=receipt["setting"], module_sha256=receipt["module"], kernel=binding["kernel"],
                bindings=binding["bindings"], live_parameters=dict(s.split("=", 1) for s in read("nvdriver-module-settings.log").splitlines()),
                guest_bar1=json.loads(read("nvdriver-bar1.json")), empty_pci_control_passed=True, first_open_seconds=opens,
                same_boot=sides, handoffs=handoffs, nvbandwidth_GB_per_s=bandwidth, supplemental_sweep_complete=sweep.exists())


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("trial", type=Path)
    parser.add_argument("--capture-live", action="store_true", help="record this completed boot's sysfs settings")
    args = parser.parse_args()
    if args.capture_live:
        capture_live(args.trial, Path("/sys"), Path("/proc/sys/kernel/random/boot_id").read_text().strip())
    else:
        print(json.dumps(summarize(args.trial), indent=2))
