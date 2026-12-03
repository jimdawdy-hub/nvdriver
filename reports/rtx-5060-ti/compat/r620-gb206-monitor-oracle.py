"""Compare state-monitor bytes from the distribution's C writer with the Rust driver."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile

parser = argparse.ArgumentParser()
parser.add_argument("vendor_src", type=Path)
parser.add_argument("cargo_profile", type=Path)
parser.add_argument("--vectors", type=Path, help="save full synthetic test cases for offline reproduction")
args = parser.parse_args()
kernel_gsp = args.vendor_src / "nvidia/src/kernel/gpu/gsp/kernel_gsp.c"
source = kernel_gsp.read_text()
start = source.index("// Setup the rm state monitor buffer arguments")
end = source.index("if (pKernelGsp->pExternalBindata", start)
fragment = source[start:end]
prefix = r'''
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include "gpu/gsp/gsp_init_args.h"
typedef struct { NvU64 pa, size; } Monitor;
typedef struct { void *pRmStateMonitorBuffer; Monitor *pRmStateMonitorBufferMD; } Gsp;
#define portMemSet memset
#define memdescGetPhysAddr(d,t,o) ((d)->pa)
#define memdescGetSize(d) ((d)->size)
static void update(GSP_ARGUMENTS_CACHED *pGspArgs, Gsp *pKernelGsp) {
'''
suffix = r'''
}
int main(void) {
    fprintf(stderr,"C layout %zu bytes; monitor address at %zu, size at %zu; external radix at %zu\n",
            sizeof(GSP_ARGUMENTS_CACHED),offsetof(GSP_ARGUMENTS_CACHED,rmStateMonitorBufferArgs.pa),
            offsetof(GSP_ARGUMENTS_CACHED,rmStateMonitorBufferArgs.size),
            offsetof(GSP_ARGUMENTS_CACHED,bindataArgs.radix3));
    for (int i=0; i<6; i++) {
        GSP_ARGUMENTS_CACHED args;
        memset(&args,0xa5,sizeof(args));
        Monitor md={i==4 ? 0 : (i==5 ? 0xfffff000ull : 0x123457000ull),RM_PAGE_SIZE};
        Gsp gsp={ (i==1 || i==3) ? NULL : &md, (i==2 || i==3) ? NULL : &md };
        update(&args,&gsp);
        if (fwrite(&args,sizeof(args),1,stdout)!=1) return 1;
    }
    return 0;
}
'''
rust = r'''
use std::io::{self, Write};
use nv_rs_core::gpu::gsp_msgq_v2::write_rm_state_monitor;
fn main() {
    for dma in [Some(0x123457000),None,None,None,Some(0),Some(0xfffff000)] {
        let mut args=[0xa5;200];
        write_rm_state_monitor(&mut args,dma).unwrap();
        io::stdout().lock().write_all(&args).unwrap();
    }
}
'''
with tempfile.TemporaryDirectory() as name:
    d = Path(name)
    (d/"reference.c").write_text(prefix+fragment+suffix)
    (d/"replacement.rs").write_text(rust)
    includes = []
    for path in ("common/inc","common/sdk/nvidia/inc","nvidia/inc/kernel"):
        includes += ["-I",str(args.vendor_src/path)]
    subprocess.run(["cc","-O2","-Wall","-Werror",*includes,str(d/"reference.c"),"-o",str(d/"reference")],check=True)
    externs=[]
    for crate in ("nv_rs_core","nv_rs_abi"):
        lib, = args.cargo_profile.rglob("lib"+crate+"-*.rlib")
        externs += ["--extern",crate+"="+str(lib),"-L","dependency="+str(lib.parent)]
    subprocess.run(["rustc","--edition=2024",*externs,str(d/"replacement.rs"),"-o",str(d/"replacement")],check=True)
    reference = subprocess.check_output([d/"reference"])
    actual = subprocess.check_output([d/"replacement"])
    assert len(reference)==6*200 and actual==reference
if args.vectors:
    fixtures = []
    names = ["both valid, above 4 GiB", "descriptor only", "CPU mapping only", "neither mapping nor descriptor",
             "both valid, device address zero", "both valid, below 4 GiB"]
    for index, name in enumerate(names):
        pos=index*200
        c, rs=reference[pos:pos+200], actual[pos:pos+200]
        # Uniform 0xa5 sentinel and the 16 changed bytes describe every byte of each fixture.
        fixture={"case":name, "initial_octet":165, "total_octets":200, "field_offset":136,
                 "c_field_octets":list(c[136:152]), "rust_field_octets":list(rs[136:152]),
                 "c_sha256":hashlib.sha256(c).hexdigest(),"rust_sha256":hashlib.sha256(rs).hexdigest()}
        for result,data in [("c",c),("rust",rs)]:
            replay=bytearray([fixture["initial_octet"]]*fixture["total_octets"])
            replay[136:152]=fixture[result+"_field_octets"]
            assert replay==data
        fixtures.append(fixture)
    args.vectors.write_text(json.dumps({"source":"synthetic C and Rust allocations", "cases":fixtures}, indent=2)+"\n")
print("NVIDIA kgspPopulateGspRmInitArgs_IMPL file SHA256",hashlib.sha256(kernel_gsp.read_bytes()).hexdigest())
print("6 matching complete RMARGS buffers, including missing allocation and valid DMA at address zero;",
      "combined SHA256",hashlib.sha256(reference).hexdigest())
