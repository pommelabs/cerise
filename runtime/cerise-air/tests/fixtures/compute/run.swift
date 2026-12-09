// Runs compute.metal's kernels on this Mac's GPU and writes their inputs,
// their results and a manifest (`cases.txt`) to a folder, for
// cerise-air's tests to compare against. See make.sh.
//
//     swiftc -O run.swift -o run && ./run compute-macos.metallib reference

import Foundation
import Metal

let args = CommandLine.arguments
let device = MTLCreateSystemDefaultDevice()!
let library = try! device.makeLibrary(URL: URL(fileURLWithPath: args[1]))
let outDir = URL(fileURLWithPath: args[2])
try? FileManager.default.createDirectory(at: outDir, withIntermediateDirectories: true)
let queue = device.makeCommandQueue()!
var manifest = "# Written by run.swift on \(device.name).\n"

func hash(_ a: UInt32, _ b: UInt32) -> UInt32 {
    var x = (a &* 0x9e37_79b9) ^ (b &* 0x85eb_ca6b)
    x ^= x >> 15
    x = x &* 0x2c1b_3c6d
    x ^= x >> 12
    return x
}

func save(_ name: String, _ data: Data) {
    try! data.write(to: outDir.appendingPathComponent(name))
}

func bytes<T>(_ a: [T]) -> Data { a.withUnsafeBufferPointer { Data(buffer: $0) } }
func u32s(_ n: Int, _ f: (Int) -> UInt32) -> Data { bytes((0..<n).map(f)) }
func i32s(_ n: Int, _ f: (Int) -> Int32) -> Data { bytes((0..<n).map(f)) }
func f32s(_ n: Int, _ f: (Int) -> Float) -> Data { bytes((0..<n).map(f)) }
func u8s(_ n: Int, _ f: (Int) -> UInt8) -> Data { Data((0..<n).map(f)) }
func unit(_ i: Int, _ salt: UInt32) -> Float { Float(hash(UInt32(i), salt) % 1000) / 1000 }
func size(_ w: Int, _ h: Int = 1, _ d: Int = 1) -> MTLSize { MTLSize(width: w, height: h, depth: d) }

enum Dispatch { case threads, groups }

struct Buf {
    var slot: Int
    var data: Data
    /// How the tests compare it: exact, f32:<tol>, f16:<tol>, sorted32,
    /// except:<word>,<word>, simd or any.
    var compare: String = "exact"
    /// Set with setBytes:length:atIndex: rather than a buffer.
    var constant = false
}

struct Tex {
    var slot: Int
    var format: MTLPixelFormat
    var name: String
    var w: Int
    var h: Int
    var bpp: Int
    var data: Data?
    var compare: String = "exact"
}

func run(_ name: String, _ kernel: String, _ d: Dispatch, grid: MTLSize, group: MTLSize,
         buffers: [Buf] = [], textures: [Tex] = [], sampler: Bool = false,
         threadgroupMemory: [(Int, Int)] = []) {
    let function = library.makeFunction(name: kernel)!
    let pipeline = try! device.makeComputePipelineState(function: function)
    let cb = queue.makeCommandBuffer()!
    let enc = cb.makeComputeCommandEncoder()!
    enc.setComputePipelineState(pipeline)
    var lines = ["case \(name) \(kernel) \(d == .threads ? "threads" : "groups") "
        + "\(grid.width) \(grid.height) \(grid.depth) \(group.width) \(group.height) \(group.depth)"]
    var mtlBuffers: [(Buf, MTLBuffer)] = []
    for b in buffers {
        let file = "\(name).buffer\(b.slot).in"
        save(file, b.data)
        if b.constant {
            b.data.withUnsafeBytes { enc.setBytes($0.baseAddress!, length: b.data.count, index: b.slot) }
            lines.append("bytes \(b.slot) \(file)")
        } else {
            let mb = b.data.withUnsafeBytes {
                device.makeBuffer(bytes: $0.baseAddress!, length: b.data.count, options: .storageModeShared)!
            }
            enc.setBuffer(mb, offset: 0, index: b.slot)
            mtlBuffers.append((b, mb))
        }
    }
    var mtlTextures: [(Tex, MTLTexture)] = []
    for t in textures {
        let desc = MTLTextureDescriptor.texture2DDescriptor(
            pixelFormat: t.format, width: t.w, height: t.h, mipmapped: false)
        desc.usage = [.shaderRead, .shaderWrite]
        let tex = device.makeTexture(descriptor: desc)!
        let initial = t.data ?? Data(count: t.w * t.h * t.bpp)
        initial.withUnsafeBytes {
            tex.replace(region: MTLRegionMake2D(0, 0, t.w, t.h), mipmapLevel: 0,
                        withBytes: $0.baseAddress!, bytesPerRow: t.w * t.bpp)
        }
        enc.setTexture(tex, index: t.slot)
        mtlTextures.append((t, tex))
    }
    if sampler {
        let sd = MTLSamplerDescriptor()
        sd.minFilter = .linear
        sd.magFilter = .linear
        sd.sAddressMode = .clampToEdge
        sd.tAddressMode = .clampToEdge
        enc.setSamplerState(device.makeSamplerState(descriptor: sd)!, index: 0)
        lines.append("sampler 0 linear clamp")
    }
    for (index, length) in threadgroupMemory {
        enc.setThreadgroupMemoryLength(length, index: index)
        lines.append("threadgroup \(index) \(length)")
    }
    switch d {
    case .threads: enc.dispatchThreads(grid, threadsPerThreadgroup: group)
    case .groups: enc.dispatchThreadgroups(grid, threadsPerThreadgroup: group)
    }
    enc.endEncoding()
    cb.commit()
    cb.waitUntilCompleted()
    if let e = cb.error { fatalError("\(name): \(e)") }
    for (b, mb) in mtlBuffers {
        let out = "\(name).buffer\(b.slot).out"
        save(out, Data(bytes: mb.contents(), count: b.data.count))
        lines.append("buffer \(b.slot) \(name).buffer\(b.slot).in \(out) \(b.compare)")
    }
    for (t, tex) in mtlTextures {
        var data = Data(count: t.w * t.h * t.bpp)
        data.withUnsafeMutableBytes {
            tex.getBytes($0.baseAddress!, bytesPerRow: t.w * t.bpp,
                         from: MTLRegionMake2D(0, 0, t.w, t.h), mipmapLevel: 0)
        }
        var input = "-"
        if let d = t.data {
            input = "\(name).texture\(t.slot).in"
            save(input, d)
        }
        let out = "\(name).texture\(t.slot).out"
        save(out, data)
        lines.append("texture \(t.slot) \(t.name) \(t.w) \(t.h) \(input) \(out) \(t.compare)")
    }
    lines.append("end")
    manifest += lines.joined(separator: "\n") + "\n"
    print("ran \(name)")
}

// Thread positions, for a grid that doesn't divide into whole threadgroups
// and for one that does.
run("grid_ids", "grid_ids", .threads, grid: size(13, 7), group: size(4, 4),
    buffers: [Buf(slot: 0, data: Data(count: 13 * 7 * 5 * 4))])
run("grid_ids_groups", "grid_ids", .groups, grid: size(3, 2), group: size(4, 4),
    buffers: [Buf(slot: 0, data: Data(count: 12 * 8 * 5 * 4))])

let params = bytes([Float(2.5).bitPattern, UInt32(1000)])
run("saxpy", "saxpy", .threads, grid: size(1000), group: size(64),
    buffers: [
        Buf(slot: 0, data: f32s(1000) { unit($0, 1) }, compare: "f32:0.000001"),
        Buf(slot: 1, data: f32s(1000) { unit($0, 2) }),
        Buf(slot: 2, data: params, constant: true),
    ])

run("reduce_sum", "reduce_sum", .groups, grid: size(4), group: size(256),
    buffers: [
        Buf(slot: 0, data: u32s(1024) { hash(UInt32($0), 3) % 1000 }),
        Buf(slot: 1, data: Data(count: 4)),
        Buf(slot: 2, data: Data(count: 16)),
    ])

run("atomics", "atomics", .threads, grid: size(100), group: size(32),
    buffers: [
        Buf(slot: 0, data: bytes([0, 0, 0xffff_ffff, 0, 0, 0, 0, 0, 0, 0xffff_ffff] as [UInt32]),
            compare: "except:5,7"),
        Buf(slot: 1, data: bytes([Int32.min, Int32.max, 0])),
        Buf(slot: 2, data: i32s(100) { Int32(hash(UInt32($0), 4) % 1000) - 500 }),
        Buf(slot: 3, data: Data(count: 400), compare: "sorted32"),
    ])

run("histogram", "histogram", .groups, grid: size(64), group: size(64),
    buffers: [
        Buf(slot: 0, data: u8s(4096) { UInt8(truncatingIfNeeded: hash(UInt32($0), 5)) }),
        Buf(slot: 1, data: Data(count: 64)),
    ])

run("prefix_sum", "prefix_sum", .groups, grid: size(4), group: size(128),
    buffers: [Buf(slot: 0, data: u32s(512) { hash(UInt32($0), 6) % 100 })],
    threadgroupMemory: [(0, 512)])

func rgba8(_ w: Int, _ h: Int, _ salt: UInt32) -> Data {
    u8s(w * h * 4) { UInt8(truncatingIfNeeded: hash(UInt32($0), salt)) }
}

run("invert", "invert", .threads, grid: size(16, 12), group: size(8, 8),
    textures: [
        Tex(slot: 0, format: .rgba8Unorm, name: "rgba8unorm", w: 16, h: 12, bpp: 4, data: rgba8(16, 12, 7)),
        Tex(slot: 1, format: .rgba8Unorm, name: "rgba8unorm", w: 16, h: 12, bpp: 4, data: nil, compare: "u8:1"),
    ])
run("brighten", "brighten", .threads, grid: size(16, 12), group: size(8, 8),
    textures: [
        Tex(slot: 0, format: .rgba8Unorm, name: "rgba8unorm", w: 16, h: 12, bpp: 4, data: rgba8(16, 12, 8),
            compare: "u8:1"),
    ])
run("brighten_r32", "brighten", .threads, grid: size(16, 12), group: size(8, 8),
    textures: [
        Tex(slot: 0, format: .r32Float, name: "r32float", w: 16, h: 12, bpp: 4,
            data: f32s(16 * 12) { unit($0, 9) }, compare: "f32:0.000001"),
    ])
run("downsample", "downsample", .threads, grid: size(8, 8), group: size(8, 8),
    textures: [
        Tex(slot: 0, format: .rgba8Unorm, name: "rgba8unorm", w: 16, h: 16, bpp: 4, data: rgba8(16, 16, 10)),
        Tex(slot: 1, format: .rgba8Unorm, name: "rgba8unorm", w: 8, h: 8, bpp: 4, data: nil, compare: "u8:2"),
    ],
    sampler: true)
run("uint_texture", "uint_texture", .threads, grid: size(8, 8), group: size(4, 4),
    textures: [Tex(slot: 0, format: .rgba8Uint, name: "rgba8uint", w: 8, h: 8, bpp: 4, data: nil)])

run("simd_ops", "simd_ops", .groups, grid: size(2), group: size(64),
    buffers: [
        Buf(slot: 0, data: f32s(128) { unit($0, 11) }),
        Buf(slot: 1, data: Data(count: 128 * 4 * 4), compare: "simd"),
    ])

run("volume", "volume", .threads, grid: size(5, 4, 3), group: size(2, 2, 2),
    buffers: [Buf(slot: 0, data: Data(count: 60 * 8), compare: "f16:0.002")])

try! manifest.write(to: outDir.appendingPathComponent("cases.txt"), atomically: true, encoding: .utf8)
