// LD_PRELOAD shim: records every ioctl a userspace process sends to /dev/nvidia* as JSON lines.
// It only reads the caller's memory (before and after the real ioctl); it changes nothing.
//
//   gcc -shared -fPIC -O1 -o nv_ioctl_capture.so nv_ioctl_capture.c -ldl
//   NV_CAPTURE_OUT=/path/capture.jsonl LD_PRELOAD=./nv_ioctl_capture.so <workload>
//
// Per record: seq, tid, dev, request, nr, rc, errno, "in" (top-level struct before), "out" (after),
// and for RM_CONTROL (0x2a) / RM_ALLOC (0x2b) the nested parameter buffer "pin"/"pout".
// Nested pointers inside a parameter buffer are not followed. UVM requests carry no size in the
// request number. The generic build dumps up to 512 readable bytes. The optional R615 build
// (build_r615.sh) restricts UVM reads to the sizes of known public R615 structures.
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <pthread.h>
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/syscall.h>
#include <sys/uio.h>
#include <unistd.h>

#ifdef NV_CAPTURE_R615
#include "uvm_linux_ioctl.h"
#define TOP_CAP (1u << 14)  // Linux x86_64 _IOC_SIZE is 14 bits.
static size_t r615_uvm_size(unsigned long request) {
#define UVM_SIZE(command) case command: return sizeof(command##_PARAMS)
    switch (request) {
        UVM_SIZE(UVM_INITIALIZE);
        UVM_SIZE(UVM_MM_INITIALIZE);
        UVM_SIZE(UVM_PAGEABLE_MEM_ACCESS);
        UVM_SIZE(UVM_REGISTER_GPU);
        UVM_SIZE(UVM_PAGEABLE_MEM_ACCESS_ON_GPU);
        UVM_SIZE(UVM_REGISTER_GPU_VASPACE);
        UVM_SIZE(UVM_UNREGISTER_GPU_VASPACE);
        UVM_SIZE(UVM_REGISTER_CHANNEL);
        UVM_SIZE(UVM_UNREGISTER_CHANNEL);
        UVM_SIZE(UVM_CREATE_EXTERNAL_RANGE);
        UVM_SIZE(UVM_MAP_EXTERNAL_ALLOCATION);
        UVM_SIZE(UVM_FREE);
        UVM_SIZE(UVM_MAP_DYNAMIC_PARALLELISM_REGION);
        UVM_SIZE(UVM_ALLOC_SEMAPHORE_POOL);
        UVM_SIZE(UVM_VALIDATE_VA_RANGE);
        default: return 0;
    }
#undef UVM_SIZE
}
#ifdef NV_CAPTURE_R615_ALLOC
static unsigned r615_alloc_size(const unsigned char *top, size_t size) {
    uint32_t klass, flags = 0;
    if (size != 32 && size != 48) return 0;
    if (size == 48) memcpy(&flags, top + 36, sizeof flags);
    if (flags != 0) return 0;  // NVOS64 FINN payloads have a different representation.
    memcpy(&klass, top + 12, sizeof klass);
    switch (klass) {
#include "r615_alloc_sizes.h"
        default: return 0;
    }
}
#endif
#else
#define TOP_CAP 1024
#endif

static FILE *out;
static pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;
static unsigned long seq;
static int (*real_ioctl)(int, unsigned long, ...);

static size_t safe_read(const void *p, void *dst, size_t n) {
    size_t done = 0;
    if (!p) return 0;
    while (done < n) {
        size_t step = 4096 - (((uintptr_t)p + done) & 4095);
        if (step > n - done) step = n - done;
        struct iovec l = {(char *)dst + done, step}, r = {(char *)p + done, step};
        if (process_vm_readv(getpid(), &l, 1, &r, 1, 0) != (ssize_t)step) break;
        done += step;
    }
    return done;
}

static void hex(const unsigned char *b, size_t n) {
    for (size_t i = 0; i < n; i++) fprintf(out, "%02x", b[i]);
}

int ioctl(int fd, unsigned long req, ...) {
    va_list ap;
    va_start(ap, req);
    void *arg = va_arg(ap, void *);
    va_end(ap);
    if (!real_ioctl) real_ioctl = dlsym(RTLD_NEXT, "ioctl");

    char link[64], dev[128];
    snprintf(link, sizeof link, "/proc/self/fd/%d", fd);
    ssize_t dn = readlink(link, dev, sizeof dev - 1);
    int nv = 0;
    if (dn > 0) {
        dev[dn] = 0;
        nv = strncmp(dev, "/dev/nvidia", 11) == 0;
    }
    if (!nv) return real_ioctl(fd, req, arg);

    if (!out) {
        const char *path = getenv("NV_CAPTURE_OUT");
#ifdef NV_CAPTURE_R615
        if (path) {
            int fd_out = open(path, O_WRONLY | O_APPEND | O_CREAT | O_CLOEXEC | O_NOFOLLOW, 0600);
            if (fd_out >= 0) {
                out = fdopen(fd_out, "a");
                if (!out) close(fd_out);
            }
        }
#else
        out = fopen(path ? path : "/dev/stderr", "a");
#endif
        if (out) setvbuf(out, NULL, _IOFBF, 1 << 16);
    }
    unsigned type = (req >> 8) & 0xff, nr = req & 0xff;
    size_t size = (req >> 16) & 0x3fff;
    int is_rm = type == 'F';
#ifdef NV_CAPTURE_R615
    int is_uvm = strcmp(dev, "/dev/nvidia-uvm") == 0 || strcmp(dev, "/dev/nvidia-rs-uvm") == 0;
    if (is_uvm) is_rm = 0;
    size_t cap = is_uvm ? r615_uvm_size(req) : (is_rm ? size : 0);
#else
    size_t cap = is_rm ? size : 512;
#endif
    if (cap > TOP_CAP) cap = TOP_CAP;

    static __thread unsigned char top_in[TOP_CAP], top_out[TOP_CAP], pin[1 << 16], pout[1 << 16];
    size_t top_in_n = 0, plen = 0;
    uint64_t pptr = 0;
    if (out) {
        top_in_n = safe_read(arg, top_in, cap);
        size_t len_offset = (nr == 0x2b && size >= 48) ? 32 : 24;
        if (is_rm && (nr == 0x2a || nr == 0x2b) && top_in_n >= len_offset + sizeof(uint32_t)) {
            uint32_t l = 0;
            memcpy(&pptr, top_in + 16, 8);
            memcpy(&l, top_in + len_offset, sizeof l);
#ifdef NV_CAPTURE_R615_ALLOC
            if (nr == 0x2b && l == 0 && pptr != 0 && top_in_n == size)
                l = r615_alloc_size(top_in, size);
#endif
            plen = l > sizeof pin ? sizeof pin : l;
        }
    }
    size_t pin_n = plen ? safe_read((void *)(uintptr_t)pptr, pin, plen) : 0;

    int rc = real_ioctl(fd, req, arg);
    int err = errno;

    if (out) {
        size_t top_out_n = safe_read(arg, top_out, cap);
        size_t pout_n = plen ? safe_read((void *)(uintptr_t)pptr, pout, plen) : 0;
        pthread_mutex_lock(&lock);
        fprintf(out, "{\"seq\":%lu,\"tid\":%ld,\"dev\":\"%s\",\"request\":\"0x%lx\",\"nr\":\"0x%x\",\"rc\":%d,\"errno\":%d,\"in\":\"",
                seq++, (long)syscall(SYS_gettid), dev, req, nr, rc, rc < 0 ? err : 0);
        hex(top_in, top_in_n);
        fprintf(out, "\",\"out\":\"");
        hex(top_out, top_out_n);
        fprintf(out, "\"");
        if (plen) {
            fprintf(out, ",\"pin\":\"");
            hex(pin, pin_n);
            fprintf(out, "\",\"pout\":\"");
            hex(pout, pout_n);
            fprintf(out, "\"");
        }
        fprintf(out, "}\n");
        fflush(out);
        pthread_mutex_unlock(&lock);
    }
    errno = err;
    return rc;
}
