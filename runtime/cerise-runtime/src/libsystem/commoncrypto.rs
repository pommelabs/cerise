//! CommonCrypto's message digests (`<CommonCrypto/CommonDigest.h>`): the
//! one-shot `CC_<ALG>(data, len, md)` functions and the `CC_<ALG>_Init`,
//! `_Update` and `_Final` streaming ones, for MD5, SHA-1 and SHA-2.
//!
//! Written for cerise from Apple's public documentation of CommonCrypto
//! (developer.apple.com, CC_SHA256(_:_:_:) and friends). The digests come
//! from the RustCrypto crates. A context's first 8 bytes hold a handle to the
//! host hasher, so a context the app copies (as Swift does with structs)
//! still finds its state; `_Final` releases it.

use std::collections::HashMap;
use std::sync::Mutex;

use cerise_abi::{HostFn, Machine, Result};
use sha2::Digest;

use super::ret;
use crate::mem;

pub(super) type Hasher = Box<dyn digest::DynDigest + Send>;

static HASHERS: Mutex<Option<(u64, HashMap<u64, Hasher>)>> = Mutex::new(None);

pub(super) fn new_hasher(alg: &str) -> Hasher {
    match alg {
        "MD5" => Box::new(md5::Md5::new()),
        "SHA1" => Box::new(sha1::Sha1::new()),
        "SHA224" => Box::new(sha2::Sha224::new()),
        "SHA256" => Box::new(sha2::Sha256::new()),
        "SHA384" => Box::new(sha2::Sha384::new()),
        _ => Box::new(sha2::Sha512::new()),
    }
}

pub(super) fn input(data: u64, len: u64) -> Vec<u8> {
    if len == 0 {
        return Vec::new();
    }
    // SAFETY: the caller passes `len` readable bytes at `data`.
    unsafe { mem::bytes(data, len as usize) }
}

pub(super) fn write_out(md: u64, digest: &[u8]) {
    for (i, &b) in digest.iter().enumerate() {
        // SAFETY: the caller passes room for the digest at `md`.
        unsafe { mem::write::<u8>(md + i as u64, b) };
    }
}

/// `unsigned char *CC_<ALG>(const void *data, CC_LONG len, unsigned char *md)`.
fn one_shot(m: &mut dyn Machine, alg: &str) -> Result<()> {
    let (data, len, md) = (m.x(0), m.x(1) & 0xffff_ffff, m.x(2));
    let mut h = new_hasher(alg);
    h.update(&input(data, len));
    write_out(md, &h.finalize());
    ret(m, md)
}

fn init(m: &mut dyn Machine, alg: &str) -> Result<()> {
    let ctx = m.x(0);
    let handle = {
        let mut g = HASHERS.lock().unwrap();
        let (next, map) = g.get_or_insert_with(|| (1, HashMap::new()));
        let handle = *next;
        *next += 1;
        map.insert(handle, new_hasher(alg));
        handle
    };
    // SAFETY: a CC_<ALG>_CTX, larger than 8 bytes.
    unsafe { mem::write::<u64>(ctx, handle) };
    ret(m, 1)
}

fn update(m: &mut dyn Machine) -> Result<()> {
    let (ctx, data, len) = (m.x(0), m.x(1), m.x(2) & 0xffff_ffff);
    // SAFETY: a context set up by `_Init`.
    let handle = unsafe { mem::read::<u64>(ctx) };
    let bytes = input(data, len);
    if let Some((_, map)) = HASHERS.lock().unwrap().as_mut() {
        if let Some(h) = map.get_mut(&handle) {
            h.update(&bytes);
        }
    }
    ret(m, 1)
}

fn finalize(m: &mut dyn Machine, alg: &str) -> Result<()> {
    let (md, ctx) = (m.x(0), m.x(1));
    // SAFETY: a context set up by `_Init`.
    let handle = unsafe { mem::read::<u64>(ctx) };
    let h = HASHERS
        .lock()
        .unwrap()
        .as_mut()
        .and_then(|(_, map)| map.remove(&handle))
        .unwrap_or_else(|| new_hasher(alg));
    write_out(md, &h.finalize());
    ret(m, 1)
}

macro_rules! digest_fns {
    ($($alg:literal),*) => {
        vec![$(
            (concat!("_CC_", $alg), (|m| one_shot(m, $alg)) as HostFn),
            (concat!("_CC_", $alg, "_Init"), |m| init(m, $alg)),
            (concat!("_CC_", $alg, "_Update"), update),
            (concat!("_CC_", $alg, "_Final"), |m| finalize(m, $alg)),
        )*]
    };
}

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    digest_fns!("MD5", "SHA1", "SHA224", "SHA256", "SHA384", "SHA512")
}

#[cfg(test)]
mod tests {
    #[test]
    fn digests_match_known_values() {
        let mut h = super::new_hasher("MD5");
        h.update(b"abc");
        let hex: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(hex, "900150983cd24fb0d6963f7d28e17f72");
        let mut h = super::new_hasher("SHA256");
        h.update(b"abc");
        let hex: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(
            hex,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
