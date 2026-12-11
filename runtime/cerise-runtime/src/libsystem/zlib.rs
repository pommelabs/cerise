//! libz (`/usr/lib/libz.1.dylib`): zlib's streaming `inflate`/`deflate`,
//! the one-shot `compress`/`uncompress`, `crc32`/`adler32`, and a small
//! `gz*` file API, on the `zlib-rs` implementation.
//!
//! The app's `z_stream` stays the app's: each call copies its buffer
//! pointers and counts in and out of a host stream kept by the struct's
//! address. The app's `zalloc`/`zfree` are never called.

use std::collections::HashMap;
use std::sync::Mutex;

use cerise_abi::{HostFn, Machine, Result};
use zlib_rs::{
    Deflate, DeflateConfig, DeflateFlush, Inflate, InflateFlush, Method, Status, Strategy,
};

use super::ret;
use crate::mem;

const Z_OK: i64 = 0;
const Z_STREAM_END: i64 = 1;
const Z_NEED_DICT: i64 = 2;
const Z_STREAM_ERROR: i64 = -2;
const Z_DATA_ERROR: i64 = -3;
const Z_MEM_ERROR: i64 = -4;
const Z_BUF_ERROR: i64 = -5;

// `struct z_stream` on arm64.
const NEXT_IN: u64 = 0;
const AVAIL_IN: u64 = 8;
const TOTAL_IN: u64 = 16;
const NEXT_OUT: u64 = 24;
const AVAIL_OUT: u64 = 32;
const TOTAL_OUT: u64 = 40;
const MSG: u64 = 48;
const STATE: u64 = 56;

enum Stream {
    /// With the `windowBits` it was made with, for `inflateReset`.
    Inflate(Box<Inflate>, i32),
    Deflate(Box<Deflate>),
}

crate::process_local! {
    static STREAMS: Mutex<HashMap<u64, Stream>> = Mutex::new(HashMap::new());
}

fn rc(m: &mut dyn Machine, v: i64) -> Result<()> {
    ret(m, v as u64)
}

/// An inflater for zlib's `windowBits`: 8–15 (zlib), -8 to -15 (raw), +16
/// (gzip) or +32 (either), or 0 (the window in the zlib header).
fn new_inflate(bits: i32) -> Option<Inflate> {
    if (-15..=-8).contains(&bits) {
        return Some(Inflate::new(false, (-bits) as u8));
    }
    let valid = matches!(bits, 0 | 8..=15 | 16 | 24..=31 | 32 | 40..=47);
    valid.then(|| Inflate::new(true, bits as u8))
}

fn new_deflate(level: i32, bits: i32, mem_level: i32, strategy: i32) -> Option<Deflate> {
    // zlib takes a window of 8 as 9.
    let bits = match bits {
        8 => 9,
        -8 => -9,
        24 => 25,
        b => b,
    };
    let bits_ok =
        (-15..=-9).contains(&bits) || (9..=15).contains(&bits) || (25..=31).contains(&bits);
    if !bits_ok || !(-1..=9).contains(&level) || !(1..=9).contains(&mem_level) {
        return None;
    }
    let config = DeflateConfig {
        level,
        method: Method::Deflated,
        window_bits: bits,
        mem_level,
        strategy: Strategy::try_from(strategy).ok()?,
    };
    Some(Deflate::new_with_config(config))
}

fn add(strm: u64, s: Stream) -> i64 {
    if strm == 0 {
        return Z_STREAM_ERROR;
    }
    // SAFETY: the caller passes a z_stream.
    unsafe {
        mem::write(strm + TOTAL_IN, 0u64);
        mem::write(strm + TOTAL_OUT, 0u64);
        mem::write(strm + MSG, 0u64);
        // A non-null state, as zlib's, for code that checks it.
        mem::write(strm + STATE, strm);
    }
    STREAMS.with(|t| t.lock().unwrap().insert(strm, s));
    Z_OK
}

/// Runs one `inflate` or `deflate` step on the app's buffers.
fn step(strm: u64, flush: i32) -> i64 {
    // SAFETY: the caller passes a z_stream naming its buffers.
    let (next_in, avail_in, next_out, avail_out) = unsafe {
        (
            mem::read::<u64>(strm + NEXT_IN),
            mem::read::<u32>(strm + AVAIL_IN) as usize,
            mem::read::<u64>(strm + NEXT_OUT),
            mem::read::<u32>(strm + AVAIL_OUT) as usize,
        )
    };
    if (next_in == 0 && avail_in > 0) || next_out == 0 {
        return Z_STREAM_ERROR;
    }
    // SAFETY: the app's buffers, of the sizes it gives.
    let input: &[u8] = if avail_in == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(next_in as *const u8, avail_in) }
    };
    let output: &mut [u8] = if avail_out == 0 {
        &mut []
    } else {
        unsafe { std::slice::from_raw_parts_mut(next_out as *mut u8, avail_out) }
    };
    let (code, used, made) = STREAMS.with(|t| {
        let mut t = t.lock().unwrap();
        match t.get_mut(&strm) {
            None => (Z_STREAM_ERROR, 0, 0),
            Some(Stream::Inflate(i, _)) => {
                let Ok(flush) = InflateFlush::try_from(flush) else {
                    return (Z_STREAM_ERROR, 0, 0);
                };
                let (a, b) = (i.total_in(), i.total_out());
                let code = match i.decompress(input, output, flush) {
                    Ok(Status::Ok) => Z_OK,
                    Ok(Status::StreamEnd) => Z_STREAM_END,
                    Ok(Status::BufError) => Z_BUF_ERROR,
                    Err(zlib_rs::InflateError::NeedDict { .. }) => Z_NEED_DICT,
                    Err(zlib_rs::InflateError::DataError) => Z_DATA_ERROR,
                    Err(zlib_rs::InflateError::MemError) => Z_MEM_ERROR,
                    Err(zlib_rs::InflateError::StreamError) => Z_STREAM_ERROR,
                };
                (code, i.total_in() - a, i.total_out() - b)
            }
            Some(Stream::Deflate(d)) => {
                let Ok(flush) = DeflateFlush::try_from(flush) else {
                    return (Z_STREAM_ERROR, 0, 0);
                };
                let (a, b) = (d.total_in(), d.total_out());
                let code = match d.compress(input, output, flush) {
                    Ok(Status::Ok) => Z_OK,
                    Ok(Status::StreamEnd) => Z_STREAM_END,
                    Ok(Status::BufError) => Z_BUF_ERROR,
                    Err(_) => Z_STREAM_ERROR,
                };
                (code, d.total_in() - a, d.total_out() - b)
            }
        }
    });
    // SAFETY: as above.
    unsafe {
        mem::write(strm + NEXT_IN, next_in + used);
        mem::write(strm + AVAIL_IN, (avail_in as u64 - used) as u32);
        mem::write(strm + TOTAL_IN, mem::read::<u64>(strm + TOTAL_IN) + used);
        mem::write(strm + NEXT_OUT, next_out + made);
        mem::write(strm + AVAIL_OUT, (avail_out as u64 - made) as u32);
        mem::write(strm + TOTAL_OUT, mem::read::<u64>(strm + TOTAL_OUT) + made);
    }
    code
}

fn end(strm: u64) -> i64 {
    match STREAMS.with(|t| t.lock().unwrap().remove(&strm)) {
        Some(_) => {
            // SAFETY: the caller passes a z_stream.
            unsafe { mem::write(strm + STATE, 0u64) };
            Z_OK
        }
        None => Z_STREAM_ERROR,
    }
}

fn reset(strm: u64, bits: Option<i32>) -> i64 {
    let r = STREAMS.with(|t| {
        let mut t = t.lock().unwrap();
        match t.get_mut(&strm) {
            Some(Stream::Inflate(i, b)) => {
                let bits = bits.unwrap_or(*b);
                match new_inflate(bits) {
                    Some(new) => {
                        **i = new;
                        *b = bits;
                        Z_OK
                    }
                    None => Z_STREAM_ERROR,
                }
            }
            Some(Stream::Deflate(d)) => {
                d.reset();
                Z_OK
            }
            None => Z_STREAM_ERROR,
        }
    });
    if r == Z_OK {
        // SAFETY: the caller passes a z_stream.
        unsafe {
            mem::write(strm + TOTAL_IN, 0u64);
            mem::write(strm + TOTAL_OUT, 0u64);
            mem::write(strm + MSG, 0u64);
        }
    }
    r
}

fn inflate_init(strm: u64, bits: i32) -> i64 {
    match new_inflate(bits) {
        Some(i) => add(strm, Stream::Inflate(Box::new(i), bits)),
        None => Z_STREAM_ERROR,
    }
}

fn deflate_init(strm: u64, level: i32, bits: i32, mem_level: i32, strategy: i32) -> i64 {
    match new_deflate(level, bits, mem_level, strategy) {
        Some(d) => add(strm, Stream::Deflate(Box::new(d))),
        None => Z_STREAM_ERROR,
    }
}

/// `compressBound`: the most `compress` can make of `n` bytes.
fn bound(n: u64) -> u64 {
    zlib_rs::compress_bound(n as usize) as u64
}

/// The whole of `input` through `stream` (finishing), or the zlib error.
fn deflate_all(level: i32, input: &[u8]) -> std::result::Result<Vec<u8>, i64> {
    let mut d = new_deflate(level, 15, 8, 0).ok_or(Z_STREAM_ERROR)?;
    let mut out = vec![0u8; bound(input.len() as u64) as usize];
    match d.compress(input, &mut out, DeflateFlush::Finish) {
        Ok(Status::StreamEnd) => {
            out.truncate(d.total_out() as usize);
            Ok(out)
        }
        _ => Err(Z_BUF_ERROR),
    }
}

/// `compress2(dest, &destLen, source, sourceLen, level)`.
fn compress2(m: &mut dyn Machine, level: i32) -> Result<()> {
    let (dest, lenp, src, n) = (m.x(0), m.x(1), m.x(2), m.x(3) as usize);
    // SAFETY: the caller passes `n` readable bytes and a uLong length.
    let input = unsafe { mem::bytes(src, n) };
    let room = unsafe { mem::read::<u64>(lenp) } as usize;
    match deflate_all(level, &input) {
        Ok(out) if out.len() <= room => {
            // SAFETY: `dest` has `room` writable bytes.
            unsafe {
                std::ptr::copy_nonoverlapping(out.as_ptr(), dest as *mut u8, out.len());
                mem::write(lenp, out.len() as u64);
            }
            rc(m, Z_OK)
        }
        Ok(_) => rc(m, Z_BUF_ERROR),
        Err(e) => rc(m, e),
    }
}

/// `uncompress(dest, &destLen, source, sourceLen)`.
fn uncompress(m: &mut dyn Machine) -> Result<()> {
    let (dest, lenp, src, n) = (m.x(0), m.x(1), m.x(2), m.x(3) as usize);
    // SAFETY: the caller passes `n` readable bytes and a uLong length.
    let input = unsafe { mem::bytes(src, n) };
    let room = unsafe { mem::read::<u64>(lenp) } as usize;
    let output: &mut [u8] = if room == 0 {
        &mut []
    } else {
        // SAFETY: `dest` has `room` writable bytes.
        unsafe { std::slice::from_raw_parts_mut(dest as *mut u8, room) }
    };
    let mut i = Inflate::new(true, 15);
    let code = match i.decompress(&input, output, InflateFlush::Finish) {
        Ok(Status::StreamEnd) => Z_OK,
        Ok(_) if i.total_in() as usize == input.len() => Z_DATA_ERROR,
        Ok(_) => Z_BUF_ERROR,
        Err(zlib_rs::InflateError::NeedDict { .. }) => Z_DATA_ERROR,
        Err(zlib_rs::InflateError::MemError) => Z_MEM_ERROR,
        Err(_) => Z_DATA_ERROR,
    };
    // SAFETY: as above.
    unsafe { mem::write(lenp, i.total_out()) };
    rc(m, code)
}

fn checksum(m: &mut dyn Machine, f: fn(u32, &[u8]) -> u32, initial: u32) -> Result<()> {
    let (start, p, n) = (m.x(0) as u32, m.x(1), m.x(2) as usize);
    if p == 0 {
        return ret(m, initial as u64);
    }
    // SAFETY: the caller passes `n` readable bytes.
    let data = unsafe { mem::bytes(p, n) };
    ret(m, f(start, &data) as u64)
}

// ---- gz files --------------------------------------------------------------------------------

/// An open `gzFile`: read files are read whole when opened; written ones
/// are compressed when closed.
struct GzFile {
    data: Vec<u8>,
    pos: usize,
    write: Option<Writer>,
    direct: bool,
}

enum Writer {
    Path(String),
    Fd(i32),
}

crate::process_local! {
    static GZ: Mutex<HashMap<u64, GzFile>> = Mutex::new(HashMap::new());
}

fn gunzip(raw: Vec<u8>) -> (Vec<u8>, bool) {
    use std::io::Read;
    if raw.starts_with(&[0x1f, 0x8b]) {
        let mut out = Vec::new();
        let mut d = flate2::read::MultiGzDecoder::new(&raw[..]);
        if d.read_to_end(&mut out).is_ok() {
            return (out, false);
        }
    }
    (raw, true)
}

fn gz_open(raw: Option<Vec<u8>>, writer: Option<Writer>) -> u64 {
    let (data, direct) = match raw {
        Some(raw) => gunzip(raw),
        None => (Vec::new(), false),
    };
    let handle = mem::leak(16);
    let f = GzFile {
        data,
        pos: 0,
        write: writer,
        direct,
    };
    GZ.with(|g| g.lock().unwrap().insert(handle, f));
    handle
}

fn gzopen(m: &mut dyn Machine) -> Result<()> {
    // SAFETY: C strings.
    let (path, mode) = unsafe { (mem::cstr(m.x(0)), mem::cstr(m.x(1))) };
    let path = super::cwd::absolute(&path);
    if mode.contains('w') || mode.contains('a') {
        return ret(m, gz_open(None, Some(Writer::Path(path))));
    }
    match crate::host::files().read(path.as_ref()) {
        Ok(raw) => ret(m, gz_open(Some(raw), None)),
        Err(_) => {
            super::process::set_errno(2);
            ret(m, 0)
        }
    }
}

fn gzdopen(m: &mut dyn Machine) -> Result<()> {
    let fd = m.x(0) as i32;
    // SAFETY: a C string.
    let mode = unsafe { mem::cstr(m.x(1)) };
    if mode.contains('w') || mode.contains('a') {
        return ret(m, gz_open(None, Some(Writer::Fd(fd))));
    }
    match super::posix::fdio::read(fd, None) {
        Ok(raw) => ret(m, gz_open(Some(raw), None)),
        Err(_) => ret(m, 0),
    }
}

fn gzread(m: &mut dyn Machine) -> Result<()> {
    let (f, p, n) = (m.x(0), m.x(1), m.x(2) as u32 as usize);
    let got = GZ.with(|g| {
        let mut g = g.lock().unwrap();
        let f = g.get_mut(&f)?;
        let k = n.min(f.data.len() - f.pos);
        // SAFETY: the caller passes `n` writable bytes.
        unsafe { std::ptr::copy_nonoverlapping(f.data[f.pos..].as_ptr(), p as *mut u8, k) };
        f.pos += k;
        Some(k as i64)
    });
    rc(m, got.unwrap_or(-1))
}

fn gzwrite(m: &mut dyn Machine) -> Result<()> {
    let (f, p, n) = (m.x(0), m.x(1), m.x(2) as u32 as usize);
    // SAFETY: the caller passes `n` readable bytes.
    let bytes = unsafe { mem::bytes(p, n) };
    let done = GZ.with(|g| {
        let mut g = g.lock().unwrap();
        let f = g.get_mut(&f).filter(|f| f.write.is_some())?;
        f.data.extend_from_slice(&bytes);
        Some(n as i64)
    });
    rc(m, done.unwrap_or(0))
}

fn gzclose(m: &mut dyn Machine) -> Result<()> {
    let Some(f) = GZ.with(|g| g.lock().unwrap().remove(&m.x(0))) else {
        return rc(m, Z_STREAM_ERROR);
    };
    let Some(w) = f.write else {
        return rc(m, Z_OK);
    };
    use std::io::Write;
    let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    let packed = e.write_all(&f.data).and_then(|()| e.finish());
    let Ok(packed) = packed else {
        return rc(m, -1);
    };
    let ok = match w {
        Writer::Path(path) => crate::host::files().write(path.as_ref(), &packed).is_ok(),
        Writer::Fd(fd) => {
            let ok = super::posix::fdio::write(fd, &packed).is_ok();
            super::posix::fdio::close(fd);
            ok
        }
    };
    rc(m, if ok { Z_OK } else { -1 })
}

fn gzdirect(m: &mut dyn Machine) -> Result<()> {
    let direct = GZ.with(|g| g.lock().unwrap().get(&m.x(0)).is_some_and(|f| f.direct));
    ret(m, direct as u64)
}

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_zlibVersion", |m| {
            thread_local! { static V: u64 = mem::leak_cstr("1.2.12"); }
            let v = V.with(|v| *v);
            ret(m, v)
        }),
        ("_inflateInit_", |m| {
            let r = inflate_init(m.x(0), 15);
            rc(m, r)
        }),
        ("_inflateInit2_", |m| {
            let r = inflate_init(m.x(0), m.x(1) as i32);
            rc(m, r)
        }),
        ("_inflate", |m| {
            let r = step(m.x(0), m.x(1) as i32);
            rc(m, r)
        }),
        ("_inflateEnd", |m| {
            let r = end(m.x(0));
            rc(m, r)
        }),
        ("_inflateReset", |m| {
            let r = reset(m.x(0), None);
            rc(m, r)
        }),
        ("_inflateReset2", |m| {
            let r = reset(m.x(0), Some(m.x(1) as i32));
            rc(m, r)
        }),
        // Gzip headers aren't reported: the app's gz_header stays as it
        // set it.
        ("_inflateGetHeader", |m| {
            let known = STREAMS.with(|t| t.lock().unwrap().contains_key(&m.x(0)));
            rc(m, if known { Z_OK } else { Z_STREAM_ERROR })
        }),
        ("_deflateInit_", |m| {
            let r = deflate_init(m.x(0), m.x(1) as i32, 15, 8, 0);
            rc(m, r)
        }),
        ("_deflateInit2_", |m| {
            let (strm, level, method, bits, mem_level, strategy) = (
                m.x(0),
                m.x(1) as i32,
                m.x(2) as i32,
                m.x(3) as i32,
                m.x(4) as i32,
                m.x(5) as i32,
            );
            let r = if method == 8 {
                deflate_init(strm, level, bits, mem_level, strategy)
            } else {
                Z_STREAM_ERROR
            };
            rc(m, r)
        }),
        ("_deflate", |m| {
            let r = step(m.x(0), m.x(1) as i32);
            rc(m, r)
        }),
        ("_deflateEnd", |m| {
            let r = end(m.x(0));
            rc(m, r)
        }),
        ("_deflateReset", |m| {
            let r = reset(m.x(0), None);
            rc(m, r)
        }),
        ("_deflateParams", |m| {
            let (strm, level) = (m.x(0), m.x(1) as i32);
            let r = STREAMS.with(|t| match t.lock().unwrap().get_mut(&strm) {
                Some(Stream::Deflate(d)) => match d.set_level(level) {
                    Ok(Status::BufError) => Z_BUF_ERROR,
                    Ok(_) => Z_OK,
                    Err(_) => Z_STREAM_ERROR,
                },
                _ => Z_STREAM_ERROR,
            });
            rc(m, r)
        }),
        // A gzip stream gets the default header (no name, time 0).
        ("_deflateSetHeader", |m| {
            let known = STREAMS.with(|t| t.lock().unwrap().contains_key(&m.x(0)));
            rc(m, if known { Z_OK } else { Z_STREAM_ERROR })
        }),
        // Room for a gzip header and trailer too.
        ("_deflateBound", |m| {
            let v = bound(m.x(1)) + 18;
            ret(m, v)
        }),
        ("_compressBound", |m| {
            let v = bound(m.x(0));
            ret(m, v)
        }),
        ("_compress", |m| compress2(m, -1)),
        ("_compress2", |m| {
            let level = m.x(4) as i32;
            compress2(m, level)
        }),
        ("_uncompress", uncompress),
        ("_crc32", |m| checksum(m, zlib_rs::crc32::crc32, 0)),
        ("_adler32", |m| checksum(m, zlib_rs::adler32::adler32, 1)),
        ("_gzopen", gzopen),
        ("_gzdopen", gzdopen),
        ("_gzread", gzread),
        ("_gzwrite", gzwrite),
        ("_gzclose", gzclose),
        ("_gzdirect", gzdirect),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A z_stream in host memory.
    fn stream() -> Box<[u64; 14]> {
        Box::new([0; 14])
    }

    fn set_buffers(s: &mut [u64; 14], input: &[u8], output: &mut [u8]) {
        let p = s.as_mut_ptr() as u64;
        // SAFETY: `s` is a z_stream-sized block.
        unsafe {
            mem::write(p + NEXT_IN, input.as_ptr() as u64);
            mem::write(p + AVAIL_IN, input.len() as u32);
            mem::write(p + NEXT_OUT, output.as_mut_ptr() as u64);
            mem::write(p + AVAIL_OUT, output.len() as u32);
        }
    }

    #[test]
    fn streams_round_trip_in_zlib_raw_and_gzip_form() {
        let text = b"FreeDOS boots in QEMU in UTM in pomme. ".repeat(50);
        for bits in [15, -15, 31] {
            let mut d = stream();
            let dp = d.as_mut_ptr() as u64;
            assert_eq!(deflate_init(dp, 6, bits, 8, 0), Z_OK);
            let mut packed = vec![0u8; 4096];
            set_buffers(&mut d, &text, &mut packed);
            assert_eq!(step(dp, 4), Z_STREAM_END);
            let n = d[TOTAL_OUT as usize / 8] as usize;
            assert!(n > 0 && n < text.len());
            assert_eq!(end(dp), Z_OK);

            let mut i = stream();
            let ip = i.as_mut_ptr() as u64;
            assert_eq!(inflate_init(ip, if bits == 31 { 47 } else { bits }), Z_OK);
            let mut out = vec![0u8; text.len() + 10];
            // In two pieces, as a stream would arrive.
            set_buffers(&mut i, &packed[..n / 2], &mut out);
            assert_eq!(step(ip, 0), Z_OK);
            let made = i[TOTAL_OUT as usize / 8] as usize;
            set_buffers(&mut i, &packed[n / 2..n], &mut out[made..]);
            assert_eq!(step(ip, 0), Z_STREAM_END);
            assert_eq!(&out[..text.len()], &text[..]);
            assert_eq!(i[TOTAL_IN as usize / 8] as usize, n);
            assert_eq!(end(ip), Z_OK);
        }
    }

    #[test]
    fn bad_window_bits_are_stream_errors() {
        let mut s = stream();
        let p = s.as_mut_ptr() as u64;
        assert_eq!(inflate_init(p, 7), Z_STREAM_ERROR);
        assert_eq!(inflate_init(p, 20), Z_STREAM_ERROR);
        assert_eq!(deflate_init(p, 6, 16, 8, 0), Z_STREAM_ERROR);
        assert_eq!(deflate_init(p, 12, 15, 8, 0), Z_STREAM_ERROR);
        assert_eq!(end(p), Z_STREAM_ERROR);
    }
}
