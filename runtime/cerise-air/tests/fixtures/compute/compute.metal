// Compute kernels for cerise-air's tests: thread positions, buffers,
// atomics, threadgroup memory and barriers, textures, SIMD groups. Written
// for cerise (MIT). `make.sh` compiles them and records what a Mac's GPU
// makes of them.

#include <metal_stdlib>
using namespace metal;

// Every thread position attribute, packed into five words a thread.
kernel void grid_ids(device uint *out [[buffer(0)]],
                     uint2 gid [[thread_position_in_grid]],
                     uint2 grid [[threads_per_grid]],
                     uint2 tid [[thread_position_in_threadgroup]],
                     uint2 tgid [[threadgroup_position_in_grid]],
                     uint2 tgsize [[threads_per_threadgroup]],
                     uint2 groups [[threadgroups_per_grid]],
                     uint tindex [[thread_index_in_threadgroup]]) {
    uint i = (gid.y * grid.x + gid.x) * 5;
    out[i] = gid.x | (gid.y << 16);
    out[i + 1] = tid.x | (tid.y << 16);
    out[i + 2] = tgid.x | (tgid.y << 16);
    out[i + 3] = tindex | (tgsize.x << 16) | (tgsize.y << 24);
    out[i + 4] = groups.x | (groups.y << 16);
}

struct Params {
    float a;
    uint n;
};

kernel void saxpy(device float *y [[buffer(0)]],
                  const device float *x [[buffer(1)]],
                  constant Params &p [[buffer(2)]],
                  uint i [[thread_position_in_grid]]) {
    if (i >= p.n) {
        return;
    }
    y[i] = p.a * x[i] + y[i];
}

// A tree reduction in threadgroup memory, then one atomic add a group.
kernel void reduce_sum(const device uint *in [[buffer(0)]],
                       device atomic_uint *total [[buffer(1)]],
                       device uint *partials [[buffer(2)]],
                       uint gid [[thread_position_in_grid]],
                       uint lid [[thread_index_in_threadgroup]],
                       uint group [[threadgroup_position_in_grid]],
                       uint size [[threads_per_threadgroup]]) {
    threadgroup uint shared[256];
    shared[lid] = in[gid];
    threadgroup_barrier(mem_flags::mem_threadgroup);
    for (uint s = size / 2; s > 0; s >>= 1) {
        if (lid < s) {
            shared[lid] += shared[lid + s];
        }
        threadgroup_barrier(mem_flags::mem_threadgroup);
    }
    if (lid == 0) {
        partials[group] = shared[0];
        atomic_fetch_add_explicit(total, shared[0], memory_order_relaxed);
    }
}

kernel void atomics(device atomic_uint *u [[buffer(0)]],
                    device atomic_int *s [[buffer(1)]],
                    const device int *vals [[buffer(2)]],
                    device uint *out [[buffer(3)]],
                    uint i [[thread_position_in_grid]]) {
    int v = vals[i];
    atomic_fetch_add_explicit(&u[0], 1u, memory_order_relaxed);
    atomic_fetch_or_explicit(&u[1], 1u << (i % 32), memory_order_relaxed);
    atomic_fetch_and_explicit(&u[2], ~(1u << (i % 31)), memory_order_relaxed);
    atomic_fetch_xor_explicit(&u[3], uint(v), memory_order_relaxed);
    out[i] = atomic_fetch_add_explicit(&u[4], 1u, memory_order_relaxed);
    uint expected = 0;
    atomic_compare_exchange_weak_explicit(&u[5], &expected, i + 1, memory_order_relaxed,
                                          memory_order_relaxed);
    atomic_store_explicit(&u[6], 7u, memory_order_relaxed);
    uint seven = atomic_load_explicit(&u[6], memory_order_relaxed);
    atomic_exchange_explicit(&u[7], i + seven, memory_order_relaxed);
    atomic_fetch_max_explicit(&s[0], v, memory_order_relaxed);
    atomic_fetch_min_explicit(&s[1], v, memory_order_relaxed);
    atomic_fetch_sub_explicit(&s[2], v, memory_order_relaxed);
    atomic_fetch_max_explicit(&u[8], uint(v + 1000), memory_order_relaxed);
    atomic_fetch_min_explicit(&u[9], uint(v + 1000), memory_order_relaxed);
}

// Atomics in threadgroup memory.
kernel void histogram(const device uchar *data [[buffer(0)]],
                      device atomic_uint *bins [[buffer(1)]],
                      uint gid [[thread_position_in_grid]],
                      uint lid [[thread_index_in_threadgroup]],
                      uint size [[threads_per_threadgroup]]) {
    threadgroup atomic_uint local[16];
    for (uint b = lid; b < 16; b += size) {
        atomic_store_explicit(&local[b], 0u, memory_order_relaxed);
    }
    threadgroup_barrier(mem_flags::mem_threadgroup);
    atomic_fetch_add_explicit(&local[data[gid] & 15], 1u, memory_order_relaxed);
    threadgroup_barrier(mem_flags::mem_threadgroup);
    for (uint b = lid; b < 16; b += size) {
        atomic_fetch_add_explicit(&bins[b], atomic_load_explicit(&local[b], memory_order_relaxed),
                                  memory_order_relaxed);
    }
}

// Threadgroup memory whose length the encoder sets
// (setThreadgroupMemoryLength:atIndex:), and an inclusive scan.
kernel void prefix_sum(device uint *data [[buffer(0)]],
                       threadgroup uint *scratch [[threadgroup(0)]],
                       uint gid [[thread_position_in_grid]],
                       uint lid [[thread_index_in_threadgroup]],
                       uint size [[threads_per_threadgroup]]) {
    scratch[lid] = data[gid];
    threadgroup_barrier(mem_flags::mem_threadgroup);
    for (uint off = 1; off < size; off <<= 1) {
        uint v = lid >= off ? scratch[lid - off] : 0;
        threadgroup_barrier(mem_flags::mem_threadgroup);
        scratch[lid] += v;
        threadgroup_barrier(mem_flags::mem_threadgroup);
    }
    data[gid] = scratch[lid];
}

kernel void invert(texture2d<float, access::read> src [[texture(0)]],
                   texture2d<float, access::write> dst [[texture(1)]],
                   uint2 gid [[thread_position_in_grid]]) {
    if (gid.x >= dst.get_width() || gid.y >= dst.get_height()) {
        return;
    }
    float4 c = src.read(gid);
    dst.write(float4(1.0 - c.rgb, c.a), gid);
}

kernel void brighten(texture2d<float, access::read_write> img [[texture(0)]],
                     uint2 gid [[thread_position_in_grid]]) {
    float4 c = img.read(gid);
    img.write(min(c * 2.0, 1.0), gid);
}

kernel void downsample(texture2d<float, access::sample> src [[texture(0)]],
                       sampler s [[sampler(0)]],
                       texture2d<float, access::write> dst [[texture(1)]],
                       uint2 gid [[thread_position_in_grid]]) {
    float2 uv = (float2(gid) + 0.5) / float2(dst.get_width(), dst.get_height());
    dst.write(src.sample(s, uv, level(0)), gid);
}

kernel void uint_texture(texture2d<uint, access::write> dst [[texture(0)]],
                         uint2 gid [[thread_position_in_grid]]) {
    dst.write(uint4(gid.x, gid.y, gid.x ^ gid.y, 255), gid);
}

kernel void simd_ops(const device float *in [[buffer(0)]],
                     device float *out [[buffer(1)]],
                     uint gid [[thread_position_in_grid]],
                     uint lane [[thread_index_in_simdgroup]],
                     uint width [[threads_per_simdgroup]]) {
    float v = in[gid];
    out[gid * 4] = simd_sum(v);
    out[gid * 4 + 1] = simd_max(v);
    out[gid * 4 + 2] = simd_shuffle(v, (lane + 1) % width);
    out[gid * 4 + 3] = float(simd_prefix_exclusive_sum(1u));
}

static float wave(float x) {
    return sin(x) * 0.5 + 0.5;
}

// A 3D grid, halves and calls.
kernel void volume(device half4 *out [[buffer(0)]],
                   uint3 gid [[thread_position_in_grid]],
                   uint3 grid [[threads_per_grid]]) {
    uint i = (gid.z * grid.y + gid.y) * grid.x + gid.x;
    float t = float(i) * 0.1;
    out[i] = half4(wave(t), cos(t), float(gid.z) / float(grid.z), (gid.x & 1) == 0 ? 1.0 : 0.0);
}
