//! Finds the shader modules in a `.metallib` file.
//!
//! Each function in a metallib is a bitcode module behind a bitcode
//! wrapper header (magic `0x0B17C0DE`, then version, offset and size, as
//! LLVM's `BitcodeWrapperHeader` documents). The library's own index is
//! not needed: every module names its entry points in its metadata.

/// The bitcode modules in a metallib, in the order they appear.
pub fn modules(lib: &[u8]) -> Vec<&[u8]> {
    const MAGIC: [u8; 4] = [0xde, 0xc0, 0x17, 0x0b];
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(p) = lib[at..].windows(4).position(|w| w == MAGIC) {
        let start = at + p;
        let word = |i: usize| {
            lib.get(start + i..start + i + 4)
                .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
        };
        match (word(8), word(12)) {
            (Some(offset), Some(size)) if start + offset + size <= lib.len() => {
                out.push(&lib[start..start + offset + size]);
                at = start + offset + size;
            }
            _ => at = start + 4,
        }
    }
    out
}
