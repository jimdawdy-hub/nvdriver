#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/stat.h>
#include <sys/sysmacros.h>
#include <unistd.h>

#include "nvos.h"
#include "class/cl0000.h"
#include "class/cl0080.h"
#include "class/cl2080.h"
#include "ctrl/ctrl0000/ctrl0000gpu.h"
#include "ctrl/ctrl0080/ctrl0080fifo.h"
#include "ctrl/ctrl2080/ctrl2080gr.h"

_Static_assert(sizeof(NVOS64_PARAMETERS) == 48 && sizeof(NVOS54_PARAMETERS) == 32, "ioctl layout");
_Static_assert(sizeof(NV0080_CTRL_FIFO_GET_ENGINE_CONTEXT_PROPERTIES_PARAMS) == 12, "FIFO properties");
_Static_assert(sizeof(NV2080_CTRL_GR_GET_ENGINE_CONTEXT_PROPERTIES_PARAMS) == 32, "GR properties");
_Static_assert(sizeof(NV2080_CTRL_GR_GET_ATTRIBUTE_BUFFER_SIZE_PARAMS) == 4, "attributes");

static int control(int fd, NvHandle client, NvHandle object, NvU32 cmd, void *data, NvU32 size)
{
    NVOS54_PARAMETERS p = { .hClient = client, .hObject = object, .cmd = cmd,
                            .params = NV_PTR_TO_NvP64(data), .paramsSize = size };
    if (ioctl(fd, _IOWR('F', 0x2a, NVOS54_PARAMETERS), &p) < 0) {
        perror("RM_CONTROL");
        return -1;
    }
    if (p.status)
        fprintf(stderr, "control 0x%x status 0x%x\n", cmd, p.status);
    return (int)p.status;
}

static NvHandle allocate(int fd, NvHandle client, NvHandle parent, NvU32 cls, void *data, NvU32 size)
{
    NVOS64_PARAMETERS p = { .hRoot = client, .hObjectParent = parent, .hClass = cls,
                            .pAllocParms = NV_PTR_TO_NvP64(data), .paramsSize = size };
    if (ioctl(fd, _IOWR('F', 0x2b, NVOS64_PARAMETERS), &p) < 0) {
        perror("RM_ALLOC");
        return 0;
    }
    if (p.status) {
        fprintf(stderr, "class 0x%x status 0x%x\n", cls, p.status);
        return 0;
    }
    return p.hObjectNew;
}

static int stock_node(const char *path, unsigned int expected_minor)
{
    struct stat record;
    return stat(path, &record) == 0 && S_ISCHR(record.st_mode) &&
           major(record.st_rdev) == 195 && minor(record.st_rdev) == expected_minor;
}

int main(int argc, char **argv)
{
    if (argc != 2 || (strcmp(argv[1], "0000:02:00.0") && strcmp(argv[1], "0000:03:00.0"))) {
        fputs("Usage: gr_sizes {0000:02:00.0|0000:03:00.0}\n", stderr);
        return 64;
    }
    const char *bdf = argv[1];
    const unsigned int bus = strcmp(bdf, "0000:02:00.0") == 0 ? 2 : 3;
    char path[160], location[64] = {0}, line[512], device[64];
    snprintf(path, sizeof path, "/sys/bus/pci/devices/%s/driver", bdf);
    struct stat bound, expected;
    if (geteuid() == 0 || stat(path, &bound) || stat("/sys/bus/pci/drivers/nvidia", &expected) ||
        bound.st_dev != expected.st_dev || bound.st_ino != expected.st_ino) {
        fputs("Requires an ordinary user and the stock driver on the selected PCI function.\n", stderr);
        return 1;
    }
    snprintf(path, sizeof path, "/proc/driver/nvidia/gpus/%s/information", bdf);
    FILE *info = fopen(path, "r");
    if (!info) { perror("stock PCI information"); return 1; }
    int device_minor = -1;
    while (fgets(line, sizeof line, info)) {
        if (sscanf(line, "Bus Location: %63s", location) == 1) continue;
        sscanf(line, "Device Minor: %d", &device_minor);
    }
    fclose(info);
    if (strcmp(location, bdf) || device_minor < 0 || device_minor >= 255) {
        fputs("Stock PCI location or device minor mismatch.\n", stderr);
        return 1;
    }
    snprintf(device, sizeof device, "/dev/nvidia%d", device_minor);
    if (!stock_node(device, (unsigned int)device_minor) || !stock_node("/dev/nvidiactl", 255)) {
        fputs("Stock device nodes do not match the PCI device's minor and driver major.\n", stderr);
        return 1;
    }

    int fd = open("/dev/nvidiactl", O_RDWR | O_CLOEXEC);
    if (fd < 0) { perror("stock control node"); return 1; }
    NvHandle client = allocate(fd, 0, 0, NV01_ROOT, NULL, 0);
    if (!client) return 1;

    /* The two captured RM IDs are 0x200 and 0x300. Confirm the target in stock's PCI registry. */
    NV0000_CTRL_GPU_GET_PCI_INFO_PARAMS pci = { .gpuId = bus == 2 ? 0x200 : 0x300 };
    if (control(fd, client, client, NV0000_CTRL_CMD_GPU_GET_PCI_INFO, &pci, sizeof pci) ||
        pci.domain != 0 || pci.bus != bus || pci.slot != 0) {
        fputs("Recorded GPU ID does not identify the selected stock PCI function.\n", stderr);
        return 1;
    }
    int gpu = open(device, O_RDWR | O_CLOEXEC);
    if (gpu < 0) { perror("stock GPU node"); return 1; }
    NV0000_CTRL_GPU_GET_ID_INFO_V2_PARAMS id = { .gpuId = pci.gpuId };
    if (control(fd, client, client, NV0000_CTRL_CMD_GPU_GET_ID_INFO_V2, &id, sizeof id)) return 1;
    NV0080_ALLOC_PARAMETERS dp = { .deviceId = id.deviceInstance };
    NvHandle dev = allocate(fd, client, client, NV01_DEVICE_0, &dp, sizeof dp);
    NV2080_ALLOC_PARAMETERS sp = { .subDeviceId = id.subDeviceInstance };
    if (!dev) return 1;
    NvHandle subdev = allocate(fd, client, dev, NV20_SUBDEVICE_0, &sp, sizeof sp);
    if (!subdev) return 1;

    printf("PCI %s stock device minor %d\n", bdf, device_minor);
    NV2080_CTRL_GR_GET_ATTRIBUTE_BUFFER_SIZE_PARAMS attr = {0};
    int ok = control(fd, client, subdev, NV2080_CTRL_CMD_GR_GET_ATTRIBUTE_BUFFER_SIZE, &attr, sizeof attr) == 0;
    if (ok) printf("attribute_size_bytes %u\n", attr.attribBufferSize);

    const unsigned indices[] = {0, 9, 16, 17, 18, 19, 20, 21, 22, 23, 24};
    puts("id fifo_ok alignment_bytes size_bytes gr_ok gr_populated gr_alignment_bytes gr_size_bytes");
    for (size_t i = 0; i < sizeof indices / sizeof indices[0]; ++i) {
        NV0080_CTRL_FIFO_GET_ENGINE_CONTEXT_PROPERTIES_PARAMS fifo = { .engineId = indices[i] };
        NV2080_CTRL_GR_GET_ENGINE_CONTEXT_PROPERTIES_PARAMS gr = { .engineId = indices[i] };
        int a = control(fd, client, dev, NV0080_CTRL_CMD_FIFO_GET_ENGINE_CONTEXT_PROPERTIES, &fifo, sizeof fifo);
        int b = control(fd, client, subdev, NV2080_CTRL_CMD_GR_GET_ENGINE_CONTEXT_PROPERTIES, &gr, sizeof gr);
        printf("%02x %u %u %u %u %u %u %u\n", indices[i], a == 0, fifo.alignment, fifo.size,
               b == 0, gr.bInfoPopulated, gr.alignment, gr.size);
        if (indices[i] == 19 && (a || b || !gr.bInfoPopulated || attr.attribBufferSize != gr.size ||
                                 fifo.size != gr.size)) ok = 0;
    }
    close(fd);
    close(gpu);
    return ok ? 0 : 1;
}
