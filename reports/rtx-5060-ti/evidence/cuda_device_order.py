"""Verify the PCI identities at the CUDA ordinals used by a benchmark."""
import argparse
import ctypes as c
import json


def device_order(lib, expected_count):
    def check(call, *args):
        status = call(*args)
        if status:
            raise RuntimeError(f"{call.__name__} returned CUDA status {status}")

    check(lib.cuInit, 0)
    count = c.c_int()
    check(lib.cuDeviceGetCount, c.byref(count))
    if count.value != expected_count:
        raise ValueError(f"CUDA saw {count.value} devices, expected {expected_count}")
    buses = []
    for ordinal in range(count.value):
        device, bus = c.c_int(), c.create_string_buffer(32)
        check(lib.cuDeviceGet, c.byref(device), ordinal)
        check(lib.cuDeviceGetPCIBusId, bus, len(bus), device)
        buses.append(bus.value.decode("ascii").lower())
    return buses


def model_ordinals(actual, expected):
    if len(actual) != len(expected) or len(set(expected)) != len(expected) or set(actual) != set(expected):
        raise ValueError(f"CUDA devices {actual} differ from the requested cards {expected}")
    return ",".join(str(actual.index(bus)) for bus in expected)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--visible-devices", action="store_true")
    parser.add_argument("expected", nargs="+")
    args = parser.parse_args()
    expected = args.expected
    actual = device_order(c.CDLL("libcuda.so.1"), len(expected))
    ordinals = model_ordinals(actual, expected)
    if args.visible_devices:
        print(ordinals)
    else:
        print(json.dumps({"cuda_ordinals_in_order": actual, "reference_pci_order": expected, "model_visible_devices": ordinals}))
