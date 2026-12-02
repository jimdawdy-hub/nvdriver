#!/bin/sh
# Build a release-specific version of the own-process ioctl recorder.
# Usage: sh build_r615.sh /path/to/open-gpu-kernel-modules-615.71.09 /path/to/capture.so
set -eu
if [ "$#" -ne 2 ]; then
    echo "Usage: $0 NVIDIA-615.71.09-SOURCE OUTPUT.so" >&2
    exit 2
fi
source_tree=$1
output=$2
if ! grep -Eq '^NVIDIA_VERSION[[:space:]]*=[[:space:]]*615\.71\.09[[:space:]]*$' "$source_tree/version.mk"; then
    echo "The R615 capture build requires the public 615.71.09 headers." >&2
    exit 1
fi
src=$(dirname "$0")
"${CC:-cc}" -O2 -Wall -Wextra -Werror -fPIC -shared -DNV_CAPTURE_R615 \
    -I"$source_tree/kernel-open/nvidia-uvm" -I"$source_tree/kernel-open/common/inc" \
    "$src/nv_ioctl_capture.c" -o "$output" -ldl -pthread
