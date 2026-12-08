# cerise-air

Translates the compiled Metal shaders that iOS apps ship (AIR, inside
`.metallib` files) into [naga](https://github.com/gfx-rs/wgpu/tree/trunk/naga)
modules, so wgpu can run them on Vulkan, DirectX 12, Metal or OpenGL, or
write them out as WGSL. It has no dependency on the rest of cerise and needs
no Apple tools.

It also has a reference interpreter (`interp`) that runs the same AIR on the
CPU. The GPU tests draw every fragment shader and run every vertex shader in
the fixtures both ways and compare the results.

## Layout

| Module | Does |
| --- | --- |
| `metallib` | Finds the bitcode modules inside a `.metallib`. |
| `bitcode` | Reads LLVM bitcode (versions 1 and 2) into a small IR (`ir`). |
| `air` | Reads entry points, arguments and function constants from AIR metadata. |
| `cfg`, `lower` | Structures the control flow and lowers a function to naga. |
| `interp` | Runs a function on the CPU. |

## Bindings

Buffers, textures and samplers keep their Metal slot `n`: buffer `n` is
binding `n`, texture `n` is binding `32 + n` and sampler `n` is binding
`160 + n`. Vertex and compute shaders use group 0 and fragment shaders
group 1. `Shader::resources` lists what a translated shader uses. Buffers
are bound as `array<u32>` storage buffers so any Metal struct layout reads
back exactly.

## Not supported yet

- Programmable blending (`[[color(n)]]` inputs, framebuffer fetch).
- Metal source (MSL) libraries; only compiled AIR.

## Examples

```sh
cargo run --example airdump -- app.metallib            # list functions
cargo run --example airwgsl -- app.metallib --print fn  # print one as WGSL
```

## Sources

Written from the LLVM bitcode format documentation and the LLVM source
(Apache-2.0 with LLVM exceptions), the `llvm-bitcode` crate, and by
observing the AIR that shipped apps contain. The test fixtures come from
Flutter (BSD 3-Clause); see `tests/fixtures/README.md`.
