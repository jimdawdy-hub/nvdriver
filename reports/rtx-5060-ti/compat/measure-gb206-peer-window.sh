#!/usr/bin/env bash
# Run between model suites on the same boot as the original two-card trial.
set -euo pipefail
compat=$(dirname -- "$(realpath "${BASH_SOURCE[0]}")")

measure_one() {
    local dir=$1 size=$2 direction=$3
    shift 3
    if [[ $direction == both ]]; then
        python3 "$compat/run-gb206-bandwidth.py" "$dir" "$size" -- "$@"
    else
        python3 - "$compat/run-gb206-bandwidth.py" "$dir" "$size" "$direction" "$@" <<'PY'
from pathlib import Path
import runpy, sys
helper, directory, size, direction, *command = sys.argv[1:]
assert direction in ("read", "write")
case = f"device_to_device_memcpy_{direction}_ce"
runpy.run_path(helper)["measure"](command, Path(directory), int(size), "-" + direction, (case,))
PY
    fi
}

publish_bandwidth() {
    python3 - "$1" <<'PY'
import json, sys
from pathlib import Path
out = Path(sys.argv[1])
for receipt in (out / "private").glob("nvbandwidth-*.exit.log"):
    data = receipt.with_name(receipt.name.removesuffix(".exit.log") + ".json")
    if data.exists():
        try:
            valid = isinstance(json.loads(data.read_text())["nvbandwidth"], dict)
        except (UnicodeError, ValueError, KeyError, TypeError):
            valid = False
        if valid:
            data.rename(out / data.name)
    receipt.rename(out / receipt.name)
PY
}

die() { echo "$*" >&2; exit 1; }
current_trial() {
    local matches=("$1"/boot[1-9]*-"$2"-"$3")
    [[ ${#matches[@]} == 1 && -d ${matches[0]} && ! -L ${matches[0]} ]] || return 1
    printf '%s\n' "${matches[0]}"
}
module_tag() {
    local name=${1##*/}
    name=${name%%-*}
    [[ $name =~ ^(boot[1-9][0-9]*)(bar16g)?$ ]] || return 1
    printf '%s\n' "${BASH_REMATCH[1]}"
}
idle() {
    local active
    active=$(systemctl list-units --type=service --state=active,activating,reloading,deactivating --plain --no-legend --no-pager \
        'nvdriver-qwen-*' 'nvdriver-deepseek-boot*' basalt-flash-next.service basalt-lan-proxy.service basalt-tailnet-proxy.service)
    [[ -z $active ]] || die "An inference service or model benchmark is active."
    if pgrep -f -- '/model-bench/(replay\.py run|nvme-replay\.sh (qwen|deepseek))([[:space:]]|$)' >/dev/null; then
        die "A model replay is active."
    fi
}

if [[ ${BASH_SOURCE[0]} != "$0" ]]; then return; fi
[[ $# == 1 || ( $# == 2 && $2 == --check ) ]] || die "Usage: measure-gb206-peer-window.sh off|on [--check]"
setting=$1
case "$setting" in off) force=0; dynamic=N ;; on) force=17; dynamic=Y ;; *) die "Expected off or on" ;; esac
[[ $(hostname) == experiment-host && $(uname -r) == 7.3.0-11-generic ]] || die "Unexpected guest or kernel"
boot=$(</proc/sys/kernel/random/boot_id)
trial=$(current_trial "$compat/trials" "$setting" "$boot") || die "Expected one trial for this boot and setting"
tag=$(module_tag "$trial") || die "Invalid trial name"
sizes=(64 128 192)
if [[ ${trial##*/} == "${tag}bar16g-"* ]]; then
    sizes+=(1024)
fi
repo="$compat/nvdriver-pr186-$tag"
mod=/sys/module/nvidia_rs
tc=<local-path>
binary="$tc/nvbandwidth/unpacked/usr/bin/nvbandwidth"
tap="$tc/vm104-nv-ioctl-capture.so"
out="$trial/peer-window"
[[ -f $trial/result.txt ]] || die "No original $tag result for this boot and setting"
[[ -d $trial/private && ! -L $trial/private && $(stat -c '%u:%g:%a' "$trial/private") == 1000:1000:700 ]] || die "Unexpected private recording directory"
[[ $(<"$mod/parameters/force_p2p") == "$force" && $(<"$mod/parameters/dyn_bar1_p2p") == "$dynamic" ]] || die "Live peer parameters differ from the setting"
git_reader=(git)
if (( EUID == 0 )); then git_reader=(runuser -u operator -- git); fi
revision=$("${git_reader[@]}" -C "$repo" rev-parse HEAD)
grep -Fxq "Build ${tag#boot} source $revision" "$compat/gb206-$tag-upstream-patch.log" || die "Unexpected $tag revision"
(cd "$compat" && sha256sum --check --status "gb206-$tag-module.sha256") || die "$tag module checksum changed"
read -r digest _ < "$compat/gb206-$tag-module.sha256"
for field in "boot_id=$boot" "module=$digest" "setting=$setting"; do
    grep -Fxq "$field" "$trial/result.txt" || die "Original trial does not match this boot, module and setting"
done
grep -Eq '^stage=(bandwidth|qwen-dispatch|pair-probes-complete-qwen-submitted)$' "$trial/result.txt" || die "Trial did not reach the two-card benchmarks"
disk_id=$(readelf -n "$repo/kernel-open/nvidia_rs.ko" | awk '/Build ID:/ { print $3 }')
live_id=$(od -An -v -tx1 -j16 "$mod/notes/.note.gnu.build-id" | tr -d ' \n')
[[ -n $disk_id && $live_id == "$disk_id" ]] || die "Loaded module differs from the validated build"
for tool in "$binary" "$tap"; do
    awk -v path="$tool" '$2 == path {print}' "$trial/benchmark-sha256.log" | sha256sum --check --status - || die "Trial benchmark executable or recorder changed"
done
cards=(0000:03:00.0 0000:02:00.0)
ns=(/usr/bin/python3 "$repo/tools/rmapi_namespace_launcher.py" --uvm-node /dev/nvidia-rs-uvm --user 1000:1000)
for i in 0 1; do
    card=${cards[i]}
    dev="/sys/bus/pci/devices/$card"
    [[ $(<"$dev/vendor") == 0x10de && $(<"$dev/device") == 0x2d04 && $(basename "$(readlink -f "$dev/driver")") == nvidia_rs ]] || die "Unexpected device or driver on $card"
    ns+=(--gpu-node "$i=/dev/nvidia-rs-rmapi-gpu$i" --bdf "$i=$card")
done
python3 - "$trial" <<'PY'
import json, sys
from pathlib import Path
trial = Path(sys.argv[1])
order = ["0000:02:00.0", "0000:03:00.0"]
bindings = json.loads((trial / "bindings.json").read_text())["bindings"]
saved = json.loads((trial / "nvdriver-cuda-order.log").read_text().splitlines()[-1])
if bindings != dict.fromkeys(order, "nvidia_rs") or saved["cuda_ordinals_in_order"] != order:
    sys.exit("Original two-card binding or CUDA order differs from the recorded benchmark configuration")
PY
idle
[[ ! -e $out && ! -L $out ]] || die "Supplemental output already exists; original results preserved"
if [[ ${2:-} == --check ]]; then echo "$tag $setting preflight passed"; exit 0; fi
(( EUID == 0 )) || die "The existing two-card namespace launcher requires root"
umask 022
export CUDA_DEVICE_ORDER=PCI_BUS_ID
unset CUDA_VISIBLE_DEVICES
mkdir -- "$out"
mkdir -m 0700 -- "$out/private"
trap 'rc=$?; trap - EXIT; publish_bandwidth "$out" || rc=1; echo "$rc" > "$out/peer-window.exit.log"; sync -f "$out"; exit "$rc"' EXIT
for direction in read write; do
    idle
    raw="$trial/private/peer-window-256-$direction.jsonl"
    runuser -u operator -- /bin/bash -c 'umask 077; set -C; : > "$1"' _ "$raw"
    rc=0
    measure_one "$out/private" 256 "$direction" "${ns[@]}" -- /usr/bin/env LD_PRELOAD="$tap" NV_CAPTURE_OUT="$raw" "$binary" || rc=$?
    [[ -s $raw ]] || die "No private recording for the 256 MiB $direction case"
    hist="$out/peer-mapping-256MiB-$direction.json"
    runuser -u operator -- python3 "$compat/reference/gb206-peer-mapping.py" "$raw" > "$out/private/histogram.tmp"
    mv -- "$out/private/histogram.tmp" "$hist"
    (( rc == 0 )) || exit "$rc"
done
for size in "${sizes[@]}"; do
    idle
    measure_one "$out/private" "$size" both "${ns[@]}" -- "$binary"
done
idle
