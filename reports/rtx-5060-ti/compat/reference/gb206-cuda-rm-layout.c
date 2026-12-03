/* Compile once per NVIDIA SDK release to compare the ordinary CUDA discovery requests. */
#include <stddef.h>
#include <stdio.h>
#include "nvtypes.h"
#include "ctrl/ctrl2080/ctrl2080gpu.h"
#include "ctrl/ctrl2080/ctrl2080nvlink.h"
#include "ctrl/ctrl2080/ctrl2080gr.h"

typedef NV2080_CTRL_GPU_QUERY_ECC_STATUS_PARAMS Ecc;
typedef NV2080_CTRL_CMD_NVLINK_GET_NVLINK_STATUS_PARAMS Links;
typedef NV2080_CTRL_GPU_GET_INFO_V2_PARAMS Info;
typedef NV2080_CTRL_CMD_GET_GPU_FABRIC_PROBE_INFO_PARAMS Fabric;
#define FIELD(T, f) printf("%-20s %5zu %5zu\n", #T "." #f, offsetof(T, f), sizeof(((T*)0)->f))
#define TYPE(T) printf("%-20s %5zu\n", #T, sizeof(T))
int main(void)
{
    TYPE(Info); FIELD(Info, gpuInfoList); TYPE(Ecc); FIELD(Ecc, units);
    FIELD(Ecc, bFatalPoisonError); FIELD(Ecc, flags); FIELD(Ecc, grRouteInfo);
    TYPE(Fabric); FIELD(Fabric, fabricCliques); FIELD(Fabric, numProbeReqs);
    TYPE(Links); FIELD(Links, enabledLinkMask); FIELD(Links, enabledLinks);
    FIELD(Links, bSublinkStateInst); FIELD(Links, bNvleModeEnabled);
    FIELD(Links, linkInfo); FIELD(Links, enabledNvlpwMask);
    TYPE(NV2080_CTRL_NVLINK_LINK_STATUS_INFO);
    TYPE(NV2080_CTRL_GPU_GET_NAME_STRING_PARAMS); TYPE(NV2080_CTRL_GPU_GET_SKYLINE_INFO_PARAMS);
    TYPE(NV2080_CTRL_GR_GET_GLOBAL_SM_ORDER_PARAMS);
}
