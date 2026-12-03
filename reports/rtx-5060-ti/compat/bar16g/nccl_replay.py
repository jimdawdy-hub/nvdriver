"""Run NVIDIA's two-GPU all-reduce with automatic and explicitly disabled peer transport."""
import hashlib
import json
import math
import os
from pathlib import Path
import re
import subprocess
import sys

CARDS = ("0000:02:00.0", "0000:03:00.0")
SIZES = [262144 * 4**i for i in range(6)]
REVISION = "826b3e67e00e479cba37196806a5e310bf1adb20"
BINARY = Path("toolchain/nccl-tests-v2.22.0/build/all_reduce_perf")
BINARY_SHA = "fb3ccb4f615d6e70ef89f175ae69066d75193088035c29481d1d606fef364f07"


def verified_results(data, log):
    ranks = re.findall(r"^#\s+Rank\s+(\d+)\s+Group\s+0\s+Pid\s+\d+\s+on\s+\S+\s+device\s+(\d+)\s+\[([0-9a-f:]+)\]", log, re.M)
    if ranks != [(str(i), str(i), card[:-2]) for i, card in enumerate(CARDS)]:
        raise ValueError("NCCL did not identify both physical GPU ranks in order")
    settings = dict(ngpus=2, nthreads=1, validation=1, warmup_iters=5, iterations=20)
    footer = data["out_of_bounds"]
    okay = footer.get("okay")
    if (any(data["config"].get(k) != v for k, v in settings.items()) or footer.get("count") != 0
            or (okay is not True and okay != "true")):
        raise ValueError("Missing successful NCCL correctness checks or changed settings")
    rows = data["results"]
    if [row["size"] for row in rows] != SIZES:
        raise ValueError("Measured collective sizes differ from the requested sweep")
    samples = []
    for row in rows:
        if (row["count"] != row["size"] // 4 or row["type"] != "float" or row["redop"] != "sum"
                or row["actual_iterations"] != 20):
            raise ValueError("Unexpected reduction shape, type or iteration count")
        record = {"bytes_per_gpu": row["size"]}
        for mode in ("out_of_place", "in_place"):
            sample = row[mode]
            if sample["nwrong"] != 0 or any(not math.isfinite(sample[k]) or sample[k] <= 0 for k in ("time","alg_bw","bus_bw")):
                raise ValueError("Missing timing or incorrect data in " + mode)
            record[mode] = dict(microseconds=sample["time"], algorithm_GB_per_s=sample["alg_bw"],
                                bus_GB_per_s=sample["bus_bw"], wrong_elements=sample["nwrong"])
        samples.append(record)
    return samples


def sha(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def transport_settings(phb_only):
    if phb_only:
        return (("phb", {"NCCL_P2P_LEVEL": "PHB"}),)
    return (("automatic", {}), ("disabled", {"NCCL_P2P_DISABLE": "1"}))


def run(out, label, phb_only=False):
    if os.getuid() != 1000 or sha(BINARY) != BINARY_SHA:
        raise ValueError("Check the benchmark account and pinned nccl-tests executable")
    state = {}
    for card in CARDS:
        dev = Path("/sys/bus/pci/devices") / card
        state[card] = dict(driver=(dev/"driver").resolve(strict=True).name, bar1_bytes=(dev/"resource1").stat().st_size)
    expected = "nvidia" if label.startswith("stock-") else "nvidia_rs"
    if {s["driver"] for s in state.values()} != {expected}:
        raise ValueError("Current GPU owners differ from the requested benchmark driver")
    out.mkdir(exist_ok=True)
    private = out / "private"
    private.mkdir(mode=0o700, exist_ok=True)
    identity = dict(boot=Path("/proc/sys/kernel/random/boot_id").read_text().strip(), driver=label,
                    gpus=state, executable=BINARY_SHA)
    if phb_only:
        identity["p2p_distance"] = "PHB"
    identity_file = private / "identity.json"
    if identity_file.exists():
        if json.loads(identity_file.read_text()) != identity:
            raise ValueError("This NCCL result directory belongs to a different hardware run")
    else:
        with identity_file.open("x") as f:
            json.dump(identity, f)
    env = dict(PATH="/usr/local/cuda/bin:/usr/bin:/bin", LANG="C", CUDA_DEVICE_ORDER="PCI_BUS_ID",
               NCCL_DEBUG="INFO", NCCL_DEBUG_SUBSYS="INIT,GRAPH,P2P,SHM", NCCL_SOCKET_IFNAME="=lo")
    order = Path(__file__).resolve().parents[2] / "evidence/cuda_device_order.py"
    env["CUDA_VISIBLE_DEVICES"] = subprocess.check_output([sys.executable, order, "--visible-devices", *CARDS], env=env, text=True).strip()
    options = ["-g","2","-b","256K","-e","256M","-f","4","-d","float","-o","sum","-w","5","-n","20","-c","1"]
    results = dict(driver=label, gpus=state, upstream_revision=REVISION, binary_sha256=BINARY_SHA,
                   options=options, bootstrap_interface="lo", nccl_debug_subsystems=env["NCCL_DEBUG_SUBSYS"], runs=[])
    for policy, settings in transport_settings(phb_only):
        raw = private / (policy + ".json")
        log = private / (policy + ".log")
        exit_file = private / (policy + ".exit")
        if exit_file.is_file():
            rc = int(exit_file.read_text())
        else:
            with log.open("x") as output:
                rc = subprocess.run(["timeout","-k","8","150",BINARY,*options,"-J",raw], env=env | settings,
                                    stdout=output, stderr=subprocess.STDOUT).returncode
            with exit_file.open("x") as f:
                print(rc, file=f)
        content = log.read_text(errors="replace")
        row = dict(nccl_p2p_transport_policy=policy, exit_code=rc, combined_log_sha256=sha(log),
                   reported_transports=sorted(set(re.findall(r"\bvia ((?:P2P|SHM|NET)(?:/[\w-]+)*)",content))),
                   status="failed")
        if phb_only:
            row["NCCL_P2P_LEVEL"] = "PHB"
        if footer := re.search(r"Out of bounds values\s+:\s*(\d+)\s+(OK|FAILED)", content):
            row["reported_out_of_bounds_count"] = int(footer[1])
        if raw.is_file():
            row["raw_json_sha256"] = sha(raw)
        if rc == 0:
            try:
                data = json.loads(raw.read_text())
                row["samples"] = verified_results(data, content)
                row.update(status="passed", nccl_version_code=data["nccl_version"])
            except (ValueError, KeyError, TypeError, OSError) as error:
                row["verification_error"] = str(error)
        else:
            row["diagnostics"] = sorted(set(re.findall(r"operation not supported|out of memory|invalid device|unhandled cuda error|no kernel image|invalid argument", content, re.I)))
        results["runs"].append(row)
        temp = out / "nccl-results.json.tmp"
        temp.write_text(json.dumps(results, indent=2) + "\n")
        temp.replace(out / "nccl-results.json")
        print(policy, row["status"], "exit", rc, row.get("verification_error", ""), flush=True)


if __name__ == "__main__":
    if len(sys.argv) not in (3, 4) or (len(sys.argv) == 4 and sys.argv[3] != "--phb-only"):
        sys.exit("Pass a new result directory, a driver label and optionally --phb-only")
    run(Path(sys.argv[1]).resolve(), sys.argv[2], phb_only=len(sys.argv) == 4)
