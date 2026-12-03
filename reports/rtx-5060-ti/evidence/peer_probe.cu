#include <cuda_runtime.h>
#include "peer_probe_routes.hpp"
#include <cstdio>
#include <cstring>
#include <vector>

static bool check(cudaError_t error, const char* call) {
    if (error == cudaSuccess) return true;
    std::fprintf(stderr, "%s: %s\n", call, cudaGetErrorString(error));
    return false;
}
#define CUDA(call) do { if (!check((call), #call)) return 1; } while (0)

__global__ void write_peer(unsigned* dst, const unsigned* src, size_t words) {
    for (size_t i = blockIdx.x * blockDim.x + threadIdx.x; i < words; i += blockDim.x * gridDim.x)
        dst[i] = src[i];
}

int main() {
    std::setvbuf(stdout, nullptr, _IOLBF, 0);
    constexpr size_t words = 65536, bytes = words * sizeof(unsigned);
    unsigned* data[2] = {};
    std::vector<unsigned> expected(words), read_expected(words), actual(words);
    for (size_t i = 0; i < words; ++i) {
        expected[i] = unsigned(i * 2654435761u) ^ 0x739ba251u;
        read_expected[i] = ~expected[i];
    }
    int capable[2] = {};
    for (int writer = 0; writer < 2; ++writer) {
        const int reader = 1 - writer;
        CUDA(cudaDeviceCanAccessPeer(&capable[writer], writer, reader));
        std::printf("CUDA%d -> CUDA%d reported_peer_access=%d\n", writer, reader, capable[writer]);
    }
    int result = run_peer_routes(capable, [&](int device) {
        CUDA(cudaSetDevice(device));
        CUDA(cudaMalloc((void**)&data[device], bytes));
        return 0;
    }, [&](int from, int to) {
        CUDA(cudaSetDevice(from));
        const auto enabled = cudaDeviceEnablePeerAccess(to, 0);
        if (enabled == cudaErrorPeerAccessAlreadyEnabled) cudaGetLastError();
        else CUDA(enabled);
        CUDA(cudaMemcpy(data[from], expected.data(), bytes, cudaMemcpyHostToDevice));
        CUDA(cudaSetDevice(to));
        CUDA(cudaMemset(data[to], 0, bytes));
        CUDA(cudaDeviceSynchronize());
        CUDA(cudaSetDevice(from));
        CUDA(cudaMemcpyPeer(data[to], to, data[from], from, bytes));
        CUDA(cudaSetDevice(to));
        CUDA(cudaMemcpy(actual.data(), data[to], bytes, cudaMemcpyDeviceToHost));
        const bool copy_ok = std::memcmp(expected.data(), actual.data(), bytes) == 0;
        std::printf("CUDA%d -> CUDA%d peer_copy_exact=%s (%zu bytes)\n", from, to, copy_ok ? "true" : "false", bytes);
        CUDA(cudaMemset(data[to], 0, bytes));
        CUDA(cudaDeviceSynchronize());
        CUDA(cudaSetDevice(from));
        write_peer<<<256, 256>>>(data[to], data[from], words);
        CUDA(cudaGetLastError());
        CUDA(cudaDeviceSynchronize());
        CUDA(cudaSetDevice(to));
        CUDA(cudaMemcpy(actual.data(), data[to], bytes, cudaMemcpyDeviceToHost));
        const bool write_ok = std::memcmp(expected.data(), actual.data(), bytes) == 0;
        std::printf("CUDA%d -> CUDA%d kernel_peer_write_exact=%s\n", from, to, write_ok ? "true" : "false");
        CUDA(cudaMemcpy(data[to], read_expected.data(), bytes, cudaMemcpyHostToDevice));
        CUDA(cudaDeviceSynchronize());
        CUDA(cudaSetDevice(from));
        CUDA(cudaMemset(data[from], 0, bytes));
        write_peer<<<256, 256>>>(data[from], data[to], words);
        CUDA(cudaGetLastError());
        CUDA(cudaDeviceSynchronize());
        CUDA(cudaMemcpy(actual.data(), data[from], bytes, cudaMemcpyDeviceToHost));
        const bool read_ok = std::memcmp(read_expected.data(), actual.data(), bytes) == 0;
        std::printf("CUDA%d -> CUDA%d kernel_peer_read_exact=%s\n", from, to, read_ok ? "true" : "false");
        return peer_route_result(copy_ok, write_ok, read_ok);
    });
    for (int k = 0; k < 2; ++k) {
        if (!data[k]) continue;
        if (!check(cudaSetDevice(k), "cudaSetDevice") || !check(cudaFree(data[k]), "cudaFree")) result = 1;
    }
    return result;
}
