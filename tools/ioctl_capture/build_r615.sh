#!/bin/sh
# Build a release-specific version of the own-process ioctl recorder.
# Pass the matching stock nvidia.ko as an optional third argument for known RM allocations.
set -eu
if [ "$#" -lt 2 ] || [ "$#" -gt 3 ]; then
    echo "Usage: $0 NVIDIA-615.71.09-SOURCE OUTPUT.so [STOCK-nvidia.ko]" >&2
    exit 2
fi
source_tree=$1
output=$2
if ! grep -Eq '^NVIDIA_VERSION[[:space:]]*=[[:space:]]*615\.71\.09[[:space:]]*$' "$source_tree/version.mk"; then
    echo "The R615 capture build requires the public 615.71.09 headers." >&2
    exit 1
fi
src=$(dirname "$0")
module=${3:-}
set --
if [ -n "$module" ]; then
    tmpdir=$(mktemp -d)
    trap 'rm -rf "$tmpdir"' EXIT
    python3 "$src/r615_alloc_sizes.py" "$module" > "$tmpdir/r615_alloc_sizes.h"
    set -- -DNV_CAPTURE_R615_ALLOC -I"$tmpdir"
fi
"${CC:-cc}" -O2 -Wall -Wextra -Werror -fPIC -shared -DNV_CAPTURE_R615 \
    "$@" \
    -I"$source_tree/kernel-open/nvidia-uvm" -I"$source_tree/kernel-open/common/inc" \
    "$src/nv_ioctl_capture.c" -o "$output" -ldl -pthread
