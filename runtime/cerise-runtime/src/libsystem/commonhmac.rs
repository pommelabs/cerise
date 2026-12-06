//! CommonCrypto's HMAC (`<CommonCrypto/CommonHMAC.h>`: `CCHmac` and
//! `CCHmacInit`/`Update`/`Final`) and key derivation
//! (`<CommonCrypto/CommonKeyDerivation.h>`: `CCKeyDerivationPBKDF` and
//! `CCCalibratePBKDF`).
//!
//! Written for cerise from Apple's public CommonCrypto documentation and
//! headers' documented constants, with HMAC as RFC 2104 defines it and
//! PBKDF2 as RFC 8018 does, over the digests in `commoncrypto`. An HMAC
//! context's first 8 bytes hold a handle to the host state, as the
//! digest contexts do.

use std::collections::HashMap;
use std::sync::Mutex;

use cerise_abi::{HostFn, Machine};

use super::commoncrypto::{input, new_hasher, write_out, Hasher};
use super::ret;
use crate::mem;

/// `kCCParamError`.
const PARAM_ERROR: i64 = -4300;

/// The digest behind a `CCHmacAlgorithm`.
fn hmac_digest(alg: u64) -> Option<&'static str> {
    Some(match alg {
        0 => "SHA1",
        1 => "MD5",
        2 => "SHA256",
        3 => "SHA384",
        4 => "SHA512",
        5 => "SHA224",
        _ => return None,
    })
}

/// The digest behind a `CCPseudoRandomAlgorithm` (`kCCPRFHmacAlgSHA1` = 1
/// and so on).
fn prf_digest(prf: u64) -> Option<&'static str> {
    Some(match prf {
        1 => "SHA1",
        2 => "SHA224",
        3 => "SHA256",
        4 => "SHA384",
        5 => "SHA512",
        _ => return None,
    })
}

fn block_size(alg: &str) -> usize {
    if matches!(alg, "SHA384" | "SHA512") {
        128
    } else {
        64
    }
}

/// An HMAC in progress: the inner hash, already fed the inner pad, and
/// the outer pad.
struct Hmac {
    alg: &'static str,
    inner: Hasher,
    outer_pad: Vec<u8>,
}

impl Hmac {
    fn new(alg: &'static str, key: &[u8]) -> Hmac {
        let block = block_size(alg);
        let mut k = if key.len() > block {
            let mut h = new_hasher(alg);
            h.update(key);
            h.finalize().to_vec()
        } else {
            key.to_vec()
        };
        k.resize(block, 0);
        let mut inner = new_hasher(alg);
        inner.update(&k.iter().map(|b| b ^ 0x36).collect::<Vec<u8>>());
        Hmac {
            alg,
            inner,
            outer_pad: k.iter().map(|b| b ^ 0x5c).collect(),
        }
    }

    fn update(&mut self, data: &[u8]) {
        self.inner.update(data);
    }

    fn finish(self) -> Vec<u8> {
        let inner = self.inner.finalize();
        let mut outer = new_hasher(self.alg);
        outer.update(&self.outer_pad);
        outer.update(&inner);
        outer.finalize().to_vec()
    }
}

fn hmac(alg: &'static str, key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut h = Hmac::new(alg, key);
    h.update(data);
    h.finish()
}

/// PBKDF2 with HMAC-`alg` as the pseudo-random function.
fn pbkdf2(alg: &'static str, password: &[u8], salt: &[u8], rounds: u32, len: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(len);
    let mut block = 1u32;
    while out.len() < len {
        let mut s = salt.to_vec();
        s.extend_from_slice(&block.to_be_bytes());
        let mut u = hmac(alg, password, &s);
        let mut t = u.clone();
        for _ in 1..rounds {
            u = hmac(alg, password, &u);
            for (a, b) in t.iter_mut().zip(&u) {
                *a ^= b;
            }
        }
        let take = (len - out.len()).min(t.len());
        out.extend_from_slice(&t[..take]);
        block += 1;
    }
    out
}

static CONTEXTS: Mutex<Option<(u64, HashMap<u64, Hmac>)>> = Mutex::new(None);

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        (
            // void CCHmac(CCHmacAlgorithm, const void *key, size_t keyLength,
            //   const void *data, size_t dataLength, void *macOut)
            "_CCHmac",
            (|m: &mut dyn Machine| {
                let (alg, key, key_len, data, len, out) =
                    (m.x(0) & 0xffff_ffff, m.x(1), m.x(2), m.x(3), m.x(4), m.x(5));
                if let Some(alg) = hmac_digest(alg) {
                    write_out(out, &hmac(alg, &input(key, key_len), &input(data, len)));
                }
                Ok(())
            }) as HostFn,
        ),
        ("_CCHmacInit", |m| {
            // void CCHmacInit(CCHmacContext *, CCHmacAlgorithm, const void *key, size_t keyLength)
            let (ctx, alg, key, key_len) = (m.x(0), m.x(1) & 0xffff_ffff, m.x(2), m.x(3));
            let Some(alg) = hmac_digest(alg) else {
                return Ok(());
            };
            let state = Hmac::new(alg, &input(key, key_len));
            let handle = {
                let mut g = CONTEXTS.lock().unwrap();
                let (next, map) = g.get_or_insert_with(|| (1, HashMap::new()));
                let handle = *next;
                *next += 1;
                map.insert(handle, state);
                handle
            };
            // SAFETY: a CCHmacContext, larger than 8 bytes.
            unsafe { mem::write::<u64>(ctx, handle) };
            Ok(())
        }),
        ("_CCHmacUpdate", |m| {
            let (ctx, data, len) = (m.x(0), m.x(1), m.x(2));
            // SAFETY: a context set up by CCHmacInit.
            let handle = unsafe { mem::read::<u64>(ctx) };
            let bytes = input(data, len);
            if let Some((_, map)) = CONTEXTS.lock().unwrap().as_mut() {
                if let Some(h) = map.get_mut(&handle) {
                    h.update(&bytes);
                }
            }
            Ok(())
        }),
        ("_CCHmacFinal", |m| {
            let (ctx, out) = (m.x(0), m.x(1));
            // SAFETY: a context set up by CCHmacInit.
            let handle = unsafe { mem::read::<u64>(ctx) };
            let state = CONTEXTS
                .lock()
                .unwrap()
                .as_mut()
                .and_then(|(_, map)| map.remove(&handle));
            if let Some(h) = state {
                write_out(out, &h.finish());
            }
            Ok(())
        }),
        ("_CCKeyDerivationPBKDF", |m| {
            // int CCKeyDerivationPBKDF(CCPBKDFAlgorithm, const char *password,
            //   size_t passwordLen, const uint8_t *salt, size_t saltLen,
            //   CCPseudoRandomAlgorithm prf, unsigned rounds,
            //   uint8_t *derivedKey, size_t derivedKeyLen)
            let (alg, password, password_len, salt, salt_len, prf, rounds, out) = (
                m.x(0) & 0xffff_ffff,
                m.x(1),
                m.x(2),
                m.x(3),
                m.x(4),
                m.x(5) & 0xffff_ffff,
                (m.x(6) & 0xffff_ffff) as u32,
                m.x(7),
            );
            // SAFETY: the ninth argument is on the stack.
            let len: u64 = unsafe { mem::read(m.sp()) };
            // kCCPBKDF2 is the only algorithm.
            let Some(prf) = prf_digest(prf).filter(|_| alg == 2) else {
                return ret(m, PARAM_ERROR as u64);
            };
            if out == 0 || len == 0 || rounds == 0 {
                return ret(m, PARAM_ERROR as u64);
            }
            let key = pbkdf2(
                prf,
                &input(password, password_len),
                &input(salt, salt_len),
                rounds,
                len as usize,
            );
            write_out(out, &key);
            ret(m, 0)
        }),
        ("_CCCalibratePBKDF", |m| {
            // uint CCCalibratePBKDF(CCPBKDFAlgorithm, size_t passwordLen,
            //   size_t saltLen, CCPseudoRandomAlgorithm, size_t derivedKeyLen,
            //   uint32_t msec): rounds that take about `msec`. Host HMACs
            // are fast; assume about 1,000 rounds a millisecond, as on a
            // phone.
            let msec = m.x(5) & 0xffff_ffff;
            ret(m, (msec * 1000).clamp(1000, u32::MAX as u64))
        }),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(b: &[u8]) -> String {
        b.iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn hmac_matches_rfc_4231() {
        // Test case 2.
        let mac = hmac("SHA256", b"Jefe", b"what do ya want for nothing?");
        assert_eq!(
            hex(&mac),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
    }

    #[test]
    fn pbkdf2_matches_rfc_6070() {
        let key = pbkdf2("SHA1", b"password", b"salt", 2, 20);
        assert_eq!(hex(&key), "ea6c014dc72d6f8ccd1ed92ace1d41f0d8de8957");
        let key = pbkdf2(
            "SHA1",
            b"passwordPASSWORDpassword",
            b"saltSALTsaltSALTsaltSALTsaltSALTsalt",
            4096,
            25,
        );
        assert_eq!(
            hex(&key),
            "3d2eec4fe41c849b80c8d83662c0e44a8b291a964cf2f07038"
        );
    }
}
