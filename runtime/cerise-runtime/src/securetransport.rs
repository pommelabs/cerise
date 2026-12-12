//! Secure Transport, the TLS of the Security framework (`SSLCreateContext`,
//! `SSLHandshake`, `SSLRead`, `SSLWrite`, ...), and the certificate trust
//! it hands to apps (`SecTrust`, `SecCertificate`, `SecPolicy`), over
//! rustls.
//!
//! A context is a rustls client connection whose records travel through
//! the app's I/O callbacks (`SSLSetIOFuncs`), so the app's own sockets,
//! blocking or not, carry them: a callback's `errSSLWouldBlock` comes back
//! from the call that needed it, and the call can be made again. Encrypted
//! bytes a callback couldn't take yet wait in the context and go out on the
//! next call. With `kSSLSessionOptionBreakOnServerAuth` set, the handshake
//! stops once with `errSSLPeerAuthCompleted` when the server's certificates
//! arrive and leaves judging them to the app (`SSLCopyPeerTrust` and
//! `SecTrustEvaluateWithError`), as on iOS; otherwise the host's
//! certificate verifier judges them during the handshake. Only the client
//! side and stream connections are supported.
//!
//! Trust evaluation checks a chain with the host's verifier (its trusted
//! roots, plus any anchors the app adds), or with the app's anchors alone
//! when it asks for only those. Built for wasm there are no host roots,
//! so only the app's anchors are trusted. Signatures in the handshake are always
//! checked.
//!
//! Behaviour follows Apple's Secure Transport and Certificate, Key, and
//! Trust Services reference documentation.

use std::io::{Read, Write};
use std::sync::{Arc, Mutex, OnceLock};

use cerise_abi::{HostFn, Machine, Result};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::client::WebPkiServerVerifier;
use rustls::crypto::CryptoProvider;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{CertificateError, ClientConfig, ClientConnection, DigitallySignedStruct};
use rustls::{RootCertStore, SignatureScheme};

use crate::foundation::{self, collections, data, error, string_value};
use crate::mem;
use crate::objc::{self, Class, Id, Payload};

// ---- Status codes -------------------------------------------------------------

const ERR_SEC_SUCCESS: i32 = 0;
const ERR_SEC_UNIMPLEMENTED: i32 = -4;
const ERR_SEC_PARAM: i32 = -50;
const ERR_SSL_PROTOCOL: i32 = -9800;
const ERR_SSL_FATAL_ALERT: i32 = -9802;
const ERR_SSL_WOULD_BLOCK: i32 = -9803;
const ERR_SSL_CLOSED_GRACEFUL: i32 = -9805;
const ERR_SSL_CLOSED_ABORT: i32 = -9806;
const ERR_SSL_X_CERT_CHAIN_INVALID: i32 = -9807;
const ERR_SSL_BAD_CERT: i32 = -9808;
const ERR_SSL_PEER_AUTH_COMPLETED: i32 = -9841;
const ERR_SEC_HOST_NAME_MISMATCH: i64 = -67602;
const ERR_SEC_NOT_TRUSTED: i64 = -67843;

/// `SSLSessionState`.
const STATE_IDLE: u32 = 0;
const STATE_HANDSHAKE: u32 = 1;
const STATE_CONNECTED: u32 = 2;
const STATE_CLOSED: u32 = 3;
const STATE_ABORTED: u32 = 4;

/// `SSLProtocol` values for TLS 1.2 and 1.3.
const TLS_12: i32 = 8;
const TLS_13: i32 = 10;

/// `SecTrustResultType`: trusted without an explicit user setting, and a
/// failure the user could override.
const TRUST_UNSPECIFIED: u32 = 4;
const TRUST_RECOVERABLE_FAILURE: u32 = 5;

/// How much to ask the read callback for at once: one TLS record.
const READ_CHUNK: usize = 16 * 1024 + 256;

// ---- Classes -----------------------------------------------------------------

#[derive(Clone, Copy)]
struct Classes {
    context: Class,
    trust: Class,
    certificate: Class,
    policy: Class,
}

crate::process_local! {
    static CLASSES: crate::process::Cell<Option<Classes>> = const { crate::process::Cell::new(None) };
}

fn classes() -> Classes {
    CLASSES.with(|c| {
        if let Some(cls) = c.get() {
            return cls;
        }
        let root = foundation::nsobject();
        let cls = Classes {
            context: objc::define_class("_SSLContext", Some(root), true),
            trust: objc::define_class("_SecTrust", Some(root), true),
            certificate: objc::define_class("_SecCertificate", Some(root), true),
            policy: objc::define_class("_SecPolicy", Some(root), true),
        };
        c.set(Some(cls));
        cls
    })
}

fn status(m: &mut dyn Machine, s: i32) -> Result<()> {
    m.set_x(0, s as i64 as u64);
    Ok(())
}

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

/// Stores `v` at `out`, if given.
fn put<T: Copy>(out: u64, v: T) {
    if out != 0 {
        // SAFETY: the caller passes room for a `T` at `out`.
        unsafe { mem::write(out, v) };
    }
}

// ---- Verification -----------------------------------------------------------

fn provider() -> Arc<CryptoProvider> {
    static PROVIDER: OnceLock<Arc<CryptoProvider>> = OnceLock::new();
    PROVIDER
        .get_or_init(|| Arc::new(rustls::crypto::ring::default_provider()))
        .clone()
}

/// The host's verifier, with its trusted roots and `extra` anchors.
#[cfg(not(target_arch = "wasm32"))]
fn host_verifier(
    extra: &[Vec<u8>],
) -> std::result::Result<Arc<dyn ServerCertVerifier>, rustls::Error> {
    static PLAIN: OnceLock<std::result::Result<Arc<dyn ServerCertVerifier>, rustls::Error>> =
        OnceLock::new();
    if extra.is_empty() {
        return PLAIN
            .get_or_init(|| {
                rustls_platform_verifier::Verifier::new(provider())
                    .map(|v| Arc::new(v) as Arc<dyn ServerCertVerifier>)
            })
            .clone();
    }
    let roots = extra.iter().map(|c| CertificateDer::from(c.clone()));
    rustls_platform_verifier::Verifier::new_with_extra_roots(roots, provider())
        .map(|v| Arc::new(v) as Arc<dyn ServerCertVerifier>)
}

/// A browser gives no trusted roots, so only the app's `extra` anchors
/// are trusted.
#[cfg(target_arch = "wasm32")]
fn host_verifier(
    extra: &[Vec<u8>],
) -> std::result::Result<Arc<dyn ServerCertVerifier>, rustls::Error> {
    anchors_verifier(extra)
}

/// A verifier trusting `anchors` alone.
fn anchors_verifier(
    anchors: &[Vec<u8>],
) -> std::result::Result<Arc<dyn ServerCertVerifier>, rustls::Error> {
    let mut store = RootCertStore::empty();
    for a in anchors {
        // An anchor rustls can't use just isn't one.
        let _ = store.add(CertificateDer::from(a.clone()));
    }
    WebPkiServerVerifier::builder_with_provider(Arc::new(store), provider())
        .build()
        .map(|v| v as Arc<dyn ServerCertVerifier>)
        .map_err(|e| rustls::Error::General(e.to_string()))
}

/// The handshake's verifier: checks signatures with the host verifier, and
/// certificates too unless the app judges them itself.
#[derive(Debug)]
struct HandshakeVerifier {
    inner: Arc<dyn ServerCertVerifier>,
    /// The app evaluates the server's trust (break on server auth).
    deferred: bool,
}

impl ServerCertVerifier for HandshakeVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp: &[u8],
        now: UnixTime,
    ) -> std::result::Result<ServerCertVerified, rustls::Error> {
        if self.deferred {
            return Ok(ServerCertVerified::assertion());
        }
        self.inner
            .verify_server_cert(end_entity, intermediates, server_name, ocsp, now)
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
        self.inner.verify_tls12_signature(message, cert, dss)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
        self.inner.verify_tls13_signature(message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.inner.supported_verify_schemes()
    }
}

/// Checks `chain` (leaf first) for `host`, or for any name when there is
/// none.
fn evaluate(
    chain: &[Vec<u8>],
    host: Option<&str>,
    anchors: &[Vec<u8>],
    anchors_only: bool,
) -> std::result::Result<(), rustls::Error> {
    let Some((leaf, rest)) = chain.split_first() else {
        return Err(rustls::Error::NoCertificatesPresented);
    };
    let verifier = if anchors_only {
        anchors_verifier(anchors)?
    } else {
        host_verifier(anchors)?
    };
    let name = host
        .and_then(|h| ServerName::try_from(h.to_string()).ok())
        .unwrap_or_else(|| ServerName::try_from("localhost").unwrap());
    let leaf = CertificateDer::from(leaf.clone());
    let rest: Vec<_> = rest
        .iter()
        .map(|c| CertificateDer::from(c.clone()))
        .collect();
    match verifier.verify_server_cert(&leaf, &rest, &name, &[], UnixTime::now()) {
        Ok(_) => Ok(()),
        // A policy without a host name doesn't check names.
        Err(rustls::Error::InvalidCertificate(
            CertificateError::NotValidForName | CertificateError::NotValidForNameContext { .. },
        )) if host.is_none() => Ok(()),
        Err(e) => Err(e),
    }
}

// ---- Contexts ----------------------------------------------------------------

#[derive(Default)]
struct Session {
    client: bool,
    datagram: bool,
    read_fn: u64,
    write_fn: u64,
    connection: u64,
    peer_name: Option<String>,
    alpn: Vec<Vec<u8>>,
    break_on_server_auth: bool,
    min: i32,
    max: i32,
    /// TLS 1.2 cipher suites the app enabled, if it chose; TLS 1.3's
    /// aren't configurable, as on iOS.
    ciphers: Option<Vec<u16>>,
    conn: Option<ClientConnection>,
    /// `errSSLPeerAuthCompleted` was returned.
    auth_reported: bool,
    /// Encrypted bytes the write callback hasn't taken yet.
    out: Vec<u8>,
    /// Decrypted bytes the app hasn't read yet.
    plain: Vec<u8>,
    peer_closed: bool,
    state: u32,
    /// Why the connection failed, once it has.
    failure: i32,
}

#[derive(Default)]
struct ContextData(Arc<Mutex<Session>>);

impl Payload for ContextData {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

type Shared = Arc<Mutex<Session>>;

fn session(ctx: Id) -> Option<Shared> {
    if ctx == 0 {
        return None;
    }
    objc::try_payload(ctx, |d: &mut ContextData| d.0.clone())
}

/// The Secure Transport status for a rustls failure.
fn failure_status(e: &rustls::Error) -> i32 {
    match e {
        rustls::Error::InvalidCertificate(CertificateError::BadEncoding) => ERR_SSL_BAD_CERT,
        rustls::Error::InvalidCertificate(_) | rustls::Error::NoCertificatesPresented => {
            ERR_SSL_X_CERT_CHAIN_INVALID
        }
        rustls::Error::AlertReceived(_) => ERR_SSL_FATAL_ALERT,
        _ => ERR_SSL_PROTOCOL,
    }
}

/// Moves rustls's pending records into the context's outgoing bytes.
fn take_records(s: &mut Session) {
    let Session { conn, out, .. } = s;
    if let Some(conn) = conn.as_mut() {
        while conn.wants_write() {
            if conn.write_tls(out).is_err() {
                break;
            }
        }
    }
}

/// Hands outgoing bytes to the write callback: 0 once all are taken, else
/// the callback's status.
fn flush(m: &mut dyn Machine, s: &Shared) -> Result<i32> {
    loop {
        let (pending, write_fn, connection) = {
            let mut g = s.lock().unwrap();
            take_records(&mut g);
            if g.out.is_empty() {
                return Ok(ERR_SEC_SUCCESS);
            }
            (g.out.clone(), g.write_fn, g.connection)
        };
        if write_fn == 0 {
            return Ok(ERR_SEC_PARAM);
        }
        let buf = mem::alloc(pending.len());
        let len = mem::alloc(8);
        // SAFETY: fresh allocations of the sizes written.
        unsafe {
            std::ptr::copy_nonoverlapping(pending.as_ptr(), buf as *mut u8, pending.len());
            mem::write(len, pending.len() as u64);
        }
        let r = m.call(write_fn, &[connection, buf, len], &[]);
        let st = m.x(0) as i32;
        // SAFETY: the callback stores how much it wrote at `len`.
        let n = (unsafe { mem::read::<u64>(len) } as usize).min(pending.len());
        mem::free(buf);
        mem::free(len);
        r?;
        s.lock().unwrap().out.drain(..n);
        if st != ERR_SEC_SUCCESS {
            return Ok(st);
        }
        if n == 0 {
            return Ok(ERR_SSL_WOULD_BLOCK);
        }
    }
}

/// Moves rustls's decrypted bytes into the context, and notes a clean close.
fn take_plaintext(s: &mut Session) {
    let Session {
        conn,
        plain,
        peer_closed,
        ..
    } = s;
    let Some(conn) = conn.as_mut() else {
        return;
    };
    let mut buf = [0u8; 4096];
    loop {
        match conn.reader().read(&mut buf) {
            Ok(0) => {
                *peer_closed = true;
                break;
            }
            Ok(n) => plain.extend_from_slice(&buf[..n]),
            Err(e) => {
                if e.kind() == std::io::ErrorKind::UnexpectedEof {
                    *peer_closed = true;
                }
                break;
            }
        }
    }
}

/// Reads once from the read callback and feeds what comes to rustls: 0 if
/// anything came, else the callback's status, or the failure rustls found.
fn fill(m: &mut dyn Machine, s: &Shared) -> Result<i32> {
    let (read_fn, connection) = {
        let g = s.lock().unwrap();
        (g.read_fn, g.connection)
    };
    if read_fn == 0 {
        return Ok(ERR_SEC_PARAM);
    }
    let buf = mem::alloc(READ_CHUNK);
    let len = mem::alloc(8);
    // SAFETY: a fresh allocation for the length.
    unsafe { mem::write(len, READ_CHUNK as u64) };
    let r = m.call(read_fn, &[connection, buf, len], &[]);
    let st = m.x(0) as i32;
    // SAFETY: the callback stores how much it read at `len`, into `buf`.
    let bytes = unsafe {
        let n = (mem::read::<u64>(len) as usize).min(READ_CHUNK);
        mem::bytes(buf, n)
    };
    mem::free(buf);
    mem::free(len);
    r?;
    let mut g = s.lock().unwrap();
    if !bytes.is_empty() {
        let mut rest = &bytes[..];
        while !rest.is_empty() {
            let Some(conn) = g.conn.as_mut() else {
                break;
            };
            let fed = conn.read_tls(&mut rest);
            let processed = conn.process_new_packets();
            if let Err(e) = processed {
                let code = failure_status(&e);
                g.state = STATE_ABORTED;
                g.failure = code;
                take_records(&mut g);
                return Ok(code);
            }
            take_plaintext(&mut g);
            if !matches!(fed, Ok(n) if n > 0) {
                break;
            }
        }
        return Ok(ERR_SEC_SUCCESS);
    }
    Ok(match st {
        ERR_SEC_SUCCESS => ERR_SSL_WOULD_BLOCK,
        st => st,
    })
}

fn create_context(m: &mut dyn Machine) -> Result<()> {
    let (side, kind) = (m.x(1), m.x(2));
    let ctx = objc::create_instance(classes().context);
    let shared = objc::payload(ctx, |d: &mut ContextData| d.0.clone());
    {
        let mut g = shared.lock().unwrap();
        // kSSLClientSide and kSSLDatagramType.
        g.client = side == 1;
        g.datagram = kind == 1;
        g.min = TLS_12;
        g.max = TLS_13;
        g.state = STATE_IDLE;
    }
    ret(m, ctx)
}

fn with_session(m: &mut dyn Machine, f: impl FnOnce(&mut Session, &[u64]) -> i32) -> Result<()> {
    let args: Vec<u64> = (0..6).map(|i| m.x(i)).collect();
    let st = match session(args[0]) {
        Some(s) => f(&mut s.lock().unwrap(), &args),
        None => ERR_SEC_PARAM,
    };
    status(m, st)
}

/// Starts the rustls connection on the first `SSLHandshake`.
fn start(s: &mut Session) -> i32 {
    if !s.client || s.datagram {
        return ERR_SEC_UNIMPLEMENTED;
    }
    let inner = match host_verifier(&[]) {
        Ok(v) => v,
        Err(_) => return ERR_SSL_PROTOCOL,
    };
    let verifier = Arc::new(HandshakeVerifier {
        inner,
        deferred: s.break_on_server_auth,
    });
    let mut versions: Vec<&'static rustls::SupportedProtocolVersion> = Vec::new();
    if s.min <= TLS_13 && s.max >= TLS_13 {
        versions.push(&rustls::version::TLS13);
    }
    if s.min <= TLS_12 && s.max >= TLS_12 {
        versions.push(&rustls::version::TLS12);
    }
    if versions.is_empty() {
        return ERR_SSL_PROTOCOL;
    }
    let mut chosen = (*provider()).clone();
    if let Some(enabled) = &s.ciphers {
        chosen.cipher_suites.retain(|c| {
            c.version() == &rustls::version::TLS13 || enabled.contains(&u16::from(c.suite()))
        });
    }
    let builder = match ClientConfig::builder_with_provider(Arc::new(chosen))
        .with_protocol_versions(&versions)
    {
        Ok(b) => b,
        Err(_) => return ERR_SSL_PROTOCOL,
    };
    let mut config = builder
        .dangerous()
        .with_custom_certificate_verifier(verifier)
        .with_no_client_auth();
    config.alpn_protocols = s.alpn.clone();
    // Without a peer name nothing checks the server's name, as on iOS.
    let name = s
        .peer_name
        .as_deref()
        .and_then(|n| ServerName::try_from(n.to_string()).ok())
        .unwrap_or_else(|| ServerName::try_from("localhost").unwrap());
    match ClientConnection::new(Arc::new(config), name) {
        Ok(c) => {
            s.conn = Some(c);
            s.state = STATE_HANDSHAKE;
            ERR_SEC_SUCCESS
        }
        Err(_) => ERR_SSL_PROTOCOL,
    }
}

fn handshake(m: &mut dyn Machine) -> Result<()> {
    let Some(s) = session(m.x(0)) else {
        return status(m, ERR_SEC_PARAM);
    };
    {
        let mut g = s.lock().unwrap();
        if g.conn.is_none() {
            let st = start(&mut g);
            if st != ERR_SEC_SUCCESS {
                return status(m, st);
            }
        }
    }
    loop {
        let st = flush(m, &s)?;
        if st != ERR_SEC_SUCCESS {
            return status(m, st);
        }
        {
            let mut g = s.lock().unwrap();
            if g.state == STATE_ABORTED {
                let f = g.failure;
                return status(m, f);
            }
            let conn = g.conn.as_ref().unwrap();
            let (certs, handshaking) = (conn.peer_certificates().is_some(), conn.is_handshaking());
            if g.break_on_server_auth && !g.auth_reported && certs {
                g.auth_reported = true;
                return status(m, ERR_SSL_PEER_AUTH_COMPLETED);
            }
            if !handshaking {
                g.state = STATE_CONNECTED;
                return status(m, ERR_SEC_SUCCESS);
            }
        }
        let st = fill(m, &s)?;
        if st != ERR_SEC_SUCCESS {
            if st != ERR_SSL_WOULD_BLOCK {
                let mut g = s.lock().unwrap();
                g.state = STATE_ABORTED;
                if g.failure == 0 {
                    g.failure = ERR_SSL_CLOSED_ABORT;
                }
                drop(g);
                // Best effort: the alert, if any, goes out.
                flush(m, &s)?;
            }
            return status(m, st);
        }
    }
}

fn ssl_read(m: &mut dyn Machine) -> Result<()> {
    let (ctx, data, len, processed) = (m.x(0), m.x(1), m.x(2) as usize, m.x(3));
    put(processed, 0u64);
    let Some(s) = session(ctx) else {
        return status(m, ERR_SEC_PARAM);
    };
    loop {
        {
            let mut g = s.lock().unwrap();
            if !g.plain.is_empty() {
                let n = g.plain.len().min(len);
                // SAFETY: the app passes room for `len` bytes at `data`.
                unsafe { std::ptr::copy_nonoverlapping(g.plain.as_ptr(), data as *mut u8, n) };
                g.plain.drain(..n);
                put(processed, n as u64);
                return status(m, ERR_SEC_SUCCESS);
            }
            if len == 0 {
                return status(m, ERR_SEC_SUCCESS);
            }
            if g.peer_closed || g.state == STATE_CLOSED {
                g.state = STATE_CLOSED;
                return status(m, ERR_SSL_CLOSED_GRACEFUL);
            }
            if g.state == STATE_ABORTED {
                let f = g.failure;
                return status(m, f);
            }
            if g.conn.is_none() {
                return status(m, ERR_SSL_PROTOCOL);
            }
        }
        let st = flush(m, &s)?;
        if st != ERR_SEC_SUCCESS && st != ERR_SSL_WOULD_BLOCK {
            return status(m, st);
        }
        let st = fill(m, &s)?;
        if st != ERR_SEC_SUCCESS && s.lock().unwrap().plain.is_empty() {
            return status(m, st);
        }
    }
}

fn ssl_write(m: &mut dyn Machine) -> Result<()> {
    let (ctx, data, len, processed) = (m.x(0), m.x(1), m.x(2) as usize, m.x(3));
    put(processed, 0u64);
    let Some(s) = session(ctx) else {
        return status(m, ERR_SEC_PARAM);
    };
    let st = flush(m, &s)?;
    if st != ERR_SEC_SUCCESS {
        return status(m, st);
    }
    if len == 0 {
        return status(m, ERR_SEC_SUCCESS);
    }
    // SAFETY: the app passes `len` bytes at `data`.
    let bytes = unsafe { mem::bytes(data, len) };
    let n = {
        let mut g = s.lock().unwrap();
        if g.state == STATE_ABORTED {
            let f = g.failure;
            return status(m, f);
        }
        if g.state == STATE_CLOSED {
            return status(m, ERR_SSL_CLOSED_GRACEFUL);
        }
        let Some(conn) = g.conn.as_mut() else {
            return status(m, ERR_SSL_PROTOCOL);
        };
        conn.writer().write(&bytes).unwrap_or(0)
    };
    put(processed, n as u64);
    let st = flush(m, &s)?;
    if st != ERR_SEC_SUCCESS && st != ERR_SSL_WOULD_BLOCK {
        return status(m, st);
    }
    // What the callback couldn't take yet goes out on the next call.
    status(m, if n > 0 { ERR_SEC_SUCCESS } else { st })
}

fn ssl_close(m: &mut dyn Machine) -> Result<()> {
    let Some(s) = session(m.x(0)) else {
        return status(m, ERR_SEC_PARAM);
    };
    {
        let mut g = s.lock().unwrap();
        let aborted = g.state == STATE_ABORTED;
        if let Some(conn) = g.conn.as_mut().filter(|_| !aborted) {
            conn.send_close_notify();
        }
        g.state = STATE_CLOSED;
    }
    let st = flush(m, &s)?;
    status(
        m,
        if st == ERR_SSL_WOULD_BLOCK {
            ERR_SEC_SUCCESS
        } else {
            st
        },
    )
}

fn copy_peer_trust(m: &mut dyn Machine) -> Result<()> {
    let (ctx, out) = (m.x(0), m.x(1));
    let Some(s) = session(ctx) else {
        return status(m, ERR_SEC_PARAM);
    };
    let (chain, host) = {
        let g = s.lock().unwrap();
        let chain: Vec<Vec<u8>> = g
            .conn
            .as_ref()
            .and_then(|c| c.peer_certificates())
            .map(|c| c.iter().map(|d| d.as_ref().to_vec()).collect())
            .unwrap_or_default();
        (chain, g.peer_name.clone())
    };
    if chain.is_empty() {
        put(out, 0u64);
        return status(m, ERR_SEC_SUCCESS);
    }
    let trust = new_trust(m, &chain)?;
    objc::payload(trust, |t: &mut TrustData| {
        t.host = host;
        t.ssl = true;
    });
    put(out, trust);
    status(m, ERR_SEC_SUCCESS)
}

fn set_alpn(m: &mut dyn Machine) -> Result<()> {
    let (ctx, protocols) = (m.x(0), m.x(1));
    let names: Vec<Vec<u8>> = collections::items(protocols)
        .into_iter()
        .filter_map(string_value)
        .map(String::into_bytes)
        .collect();
    let Some(s) = session(ctx) else {
        return status(m, ERR_SEC_PARAM);
    };
    s.lock().unwrap().alpn = names;
    status(m, ERR_SEC_SUCCESS)
}

fn copy_alpn(m: &mut dyn Machine) -> Result<()> {
    let (ctx, out) = (m.x(0), m.x(1));
    let Some(s) = session(ctx) else {
        return status(m, ERR_SEC_PARAM);
    };
    let chosen = s
        .lock()
        .unwrap()
        .conn
        .as_ref()
        .and_then(|c| c.alpn_protocol().map(<[u8]>::to_vec));
    let array = match chosen {
        Some(p) => {
            let name = foundation::string(&String::from_utf8_lossy(&p));
            objc::retain(collections::array(&[name]))
        }
        None => 0,
    };
    put(out, array);
    status(m, ERR_SEC_SUCCESS)
}

/// The cipher suites rustls offers, by IANA number.
fn supported_ciphers() -> Vec<u16> {
    provider()
        .cipher_suites
        .iter()
        .map(|c| u16::from(c.suite()))
        .collect()
}

fn enabled_ciphers(s: &Session) -> Vec<u16> {
    let all = supported_ciphers();
    match &s.ciphers {
        Some(e) => all.into_iter().filter(|c| e.contains(c)).collect(),
        None => all,
    }
}

/// Copies `ciphers` into the app's buffer at `out`, whose size is at
/// `count`, and stores how many were copied there.
fn write_ciphers(ciphers: &[u16], out: u64, count: u64) -> i32 {
    if out == 0 || count == 0 {
        return ERR_SEC_PARAM;
    }
    // SAFETY: `count` points at the buffer's size, in cipher suites.
    let room = unsafe { mem::read::<u64>(count) } as usize;
    let n = ciphers.len().min(room);
    for (i, c) in ciphers[..n].iter().enumerate() {
        put(out + 2 * i as u64, *c);
    }
    put(count, n as u64);
    ERR_SEC_SUCCESS
}

fn context_functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_SSLCreateContext", create_context),
        ("_SSLHandshake", handshake),
        ("_SSLRead", ssl_read),
        ("_SSLWrite", ssl_write),
        ("_SSLClose", ssl_close),
        ("_SSLCopyPeerTrust", copy_peer_trust),
        ("_SSLSetALPNProtocols", set_alpn),
        ("_SSLCopyALPNProtocols", copy_alpn),
        ("_SSLSetIOFuncs", |m| {
            with_session(m, |s, a| {
                s.read_fn = a[1];
                s.write_fn = a[2];
                ERR_SEC_SUCCESS
            })
        }),
        ("_SSLSetConnection", |m| {
            with_session(m, |s, a| {
                s.connection = a[1];
                ERR_SEC_SUCCESS
            })
        }),
        ("_SSLGetConnection", |m| {
            with_session(m, |s, a| {
                put(a[1], s.connection);
                ERR_SEC_SUCCESS
            })
        }),
        ("_SSLSetPeerDomainName", |m| {
            let (name, len) = (m.x(1), m.x(2) as usize);
            // SAFETY: the app passes `len` bytes at `name`.
            let bytes = if name == 0 {
                Vec::new()
            } else {
                unsafe { mem::bytes(name, len) }
            };
            let name = String::from_utf8_lossy(&bytes)
                .trim_end_matches('\0')
                .to_string();
            with_session(m, move |s, _| {
                s.peer_name = (!name.is_empty()).then_some(name);
                ERR_SEC_SUCCESS
            })
        }),
        ("_SSLGetPeerDomainNameLength", |m| {
            with_session(m, |s, a| {
                put(a[1], s.peer_name.as_ref().map_or(0, String::len) as u64);
                ERR_SEC_SUCCESS
            })
        }),
        ("_SSLGetPeerDomainName", |m| {
            with_session(m, |s, a| {
                let name = s.peer_name.clone().unwrap_or_default();
                // SAFETY: `a[2]` points at the buffer's size.
                let room = if a[2] == 0 {
                    0
                } else {
                    (unsafe { mem::read::<u64>(a[2]) }) as usize
                };
                let n = name.len().min(room);
                // SAFETY: the app passes room for `room` bytes at `a[1]`.
                unsafe { std::ptr::copy_nonoverlapping(name.as_ptr(), a[1] as *mut u8, n) };
                put(a[2], n as u64);
                ERR_SEC_SUCCESS
            })
        }),
        ("_SSLSetSessionOption", |m| {
            with_session(m, |s, a| {
                // kSSLSessionOptionBreakOnServerAuth; the others don't
                // change what a client does here.
                if a[1] == 0 {
                    s.break_on_server_auth = a[2] & 0xff != 0;
                }
                ERR_SEC_SUCCESS
            })
        }),
        ("_SSLGetSessionOption", |m| {
            with_session(m, |s, a| {
                put(a[2], (a[1] == 0 && s.break_on_server_auth) as u8);
                ERR_SEC_SUCCESS
            })
        }),
        ("_SSLSetProtocolVersionMin", |m| {
            with_session(m, |s, a| {
                s.min = a[1] as i32;
                ERR_SEC_SUCCESS
            })
        }),
        ("_SSLSetProtocolVersionMax", |m| {
            with_session(m, |s, a| {
                s.max = a[1] as i32;
                ERR_SEC_SUCCESS
            })
        }),
        ("_SSLGetProtocolVersionMin", |m| {
            with_session(m, |s, a| {
                put(a[1], s.min);
                ERR_SEC_SUCCESS
            })
        }),
        ("_SSLGetProtocolVersionMax", |m| {
            with_session(m, |s, a| {
                put(a[1], s.max);
                ERR_SEC_SUCCESS
            })
        }),
        ("_SSLGetNegotiatedProtocolVersion", |m| {
            with_session(m, |s, a| {
                let v = match s.conn.as_ref().and_then(|c| c.protocol_version()) {
                    Some(rustls::ProtocolVersion::TLSv1_3) => TLS_13,
                    Some(rustls::ProtocolVersion::TLSv1_2) => TLS_12,
                    // kSSLProtocolUnknown.
                    _ => 0,
                };
                put(a[1], v);
                ERR_SEC_SUCCESS
            })
        }),
        ("_SSLGetSessionState", |m| {
            with_session(m, |s, a| {
                put(a[1], s.state);
                ERR_SEC_SUCCESS
            })
        }),
        ("_SSLGetBufferedReadSize", |m| {
            with_session(m, |s, a| {
                put(a[1], s.plain.len() as u64);
                ERR_SEC_SUCCESS
            })
        }),
        // Resumption and ticket settings: rustls resumes on its own terms.
        ("_SSLSetPeerID", |m| with_session(m, |_, _| ERR_SEC_SUCCESS)),
        ("_SSLSetSessionTicketsEnabled", |m| {
            with_session(m, |_, _| ERR_SEC_SUCCESS)
        }),
        ("_SSLGetNumberSupportedCiphers", |m| {
            with_session(m, |_, a| {
                put(a[1], supported_ciphers().len() as u64);
                ERR_SEC_SUCCESS
            })
        }),
        ("_SSLGetSupportedCiphers", |m| {
            with_session(m, |_, a| write_ciphers(&supported_ciphers(), a[1], a[2]))
        }),
        ("_SSLGetNumberEnabledCiphers", |m| {
            with_session(m, |s, a| {
                put(a[1], enabled_ciphers(s).len() as u64);
                ERR_SEC_SUCCESS
            })
        }),
        ("_SSLGetEnabledCiphers", |m| {
            with_session(m, |s, a| write_ciphers(&enabled_ciphers(s), a[1], a[2]))
        }),
        ("_SSLSetEnabledCiphers", |m| {
            with_session(m, |s, a| {
                let (list, n) = (a[1], a[2] as usize);
                if list == 0 && n > 0 {
                    return ERR_SEC_PARAM;
                }
                // SAFETY: the app passes `n` cipher suites at `list`.
                let ids = (0..n)
                    .map(|i| unsafe { mem::read::<u16>(list + 2 * i as u64) })
                    .collect();
                s.ciphers = Some(ids);
                ERR_SEC_SUCCESS
            })
        }),
        ("_SSLGetNegotiatedCipher", |m| {
            with_session(m, |s, a| {
                let Some(c) = s.conn.as_ref().and_then(|c| c.negotiated_cipher_suite()) else {
                    return ERR_SEC_PARAM;
                };
                put(a[1], u16::from(c.suite()));
                ERR_SEC_SUCCESS
            })
        }),
        ("_SSLGetClientCertificateState", |m| {
            with_session(m, |_, a| {
                // kSSLClientCertNone: client certificates aren't supported.
                put(a[1], 0u32);
                ERR_SEC_SUCCESS
            })
        }),
        ("_SSLGetPeerID", |m| {
            with_session(m, |_, a| {
                put(a[1], 0u64);
                put(a[2], 0u64);
                ERR_SEC_SUCCESS
            })
        }),
        // The older switch for single versions: the range set with
        // SSLSetProtocolVersionMin and Max decides.
        ("_SSLSetProtocolVersionEnabled", |m| {
            with_session(m, |_, _| ERR_SEC_SUCCESS)
        }),
        // Client certificates aren't supported; clearing them is fine.
        ("_SSLSetCertificate", |m| {
            with_session(m, |_, a| {
                if a[1] == 0 || collections::items(a[1]).is_empty() {
                    ERR_SEC_SUCCESS
                } else {
                    ERR_SEC_UNIMPLEMENTED
                }
            })
        }),
        ("_SSLSetClientSideAuthenticate", |m| {
            with_session(m, |_, _| ERR_SEC_UNIMPLEMENTED)
        }),
    ]
}

// ---- Certificates, policies and trust -----------------------------------------

#[derive(Default)]
struct CertificateData(Vec<u8>);

impl Payload for CertificateData {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[derive(Default)]
struct PolicyData {
    ssl: bool,
    host: Option<String>,
}

impl Payload for PolicyData {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[derive(Default)]
struct TrustData {
    /// The certificates, leaf first, retained.
    certs: Vec<Id>,
    ssl: bool,
    host: Option<String>,
    anchors: Vec<Vec<u8>>,
    anchors_only: bool,
}

impl Payload for TrustData {
    fn references(&self) -> Vec<Id> {
        self.certs.clone()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// A new certificate (retain count one).
fn new_certificate(der: &[u8]) -> Id {
    let cert = objc::create_instance(classes().certificate);
    objc::payload(cert, |c: &mut CertificateData| c.0 = der.to_vec());
    cert
}

fn certificate_der(obj: Id) -> Option<Vec<u8>> {
    if obj == 0 {
        return None;
    }
    objc::try_payload(obj, |c: &mut CertificateData| c.0.clone())
}

/// A new trust (retain count one) for `chain`, leaf first.
fn new_trust(_m: &mut dyn Machine, chain: &[Vec<u8>]) -> Result<Id> {
    let trust = objc::create_instance(classes().trust);
    let certs: Vec<Id> = chain.iter().map(|d| new_certificate(d)).collect();
    objc::payload(trust, |t: &mut TrustData| t.certs = certs);
    Ok(trust)
}

/// A certificate or an array of them.
fn certificates_in(obj: Id) -> Vec<Vec<u8>> {
    if let Some(d) = certificate_der(obj) {
        return vec![d];
    }
    if obj == 0 {
        return Vec::new();
    }
    collections::items(obj)
        .into_iter()
        .filter_map(certificate_der)
        .collect()
}

/// A policy or an array of them: whether any is SSL, and its host name.
fn apply_policies(t: &mut TrustData, obj: Id) {
    let mut policies = Vec::new();
    if obj != 0 {
        if objc::try_payload(obj, |_: &mut PolicyData| ()).is_some() {
            policies.push(obj);
        } else {
            policies = collections::items(obj);
        }
    }
    t.ssl = false;
    t.host = None;
    for p in policies {
        if let Some((ssl, host)) =
            objc::try_payload(p, |p: &mut PolicyData| (p.ssl, p.host.clone()))
        {
            if ssl {
                t.ssl = true;
                t.host = host;
            }
        }
    }
}

/// A trust's chain, host name, anchors, and whether only the anchors count.
type TrustParts = (Vec<Vec<u8>>, Option<String>, Vec<Vec<u8>>, bool);

fn trust_parts(trust: Id) -> Option<TrustParts> {
    if trust == 0 {
        return None;
    }
    let (certs, host, anchors, only) = objc::try_payload(trust, |t: &mut TrustData| {
        (
            t.certs.clone(),
            t.host.clone(),
            t.anchors.clone(),
            t.anchors_only,
        )
    })?;
    let chain = certs.into_iter().filter_map(certificate_der).collect();
    Some((chain, host, anchors, only))
}

fn evaluate_trust(trust: Id) -> std::result::Result<(), rustls::Error> {
    let Some((chain, host, anchors, only)) = trust_parts(trust) else {
        return Err(rustls::Error::NoCertificatesPresented);
    };
    evaluate(&chain, host.as_deref(), &anchors, only)
}

fn evaluate_with_error(m: &mut dyn Machine) -> Result<()> {
    let (trust, out) = (m.x(0), m.x(1));
    match evaluate_trust(trust) {
        Ok(()) => {
            put(out, 0u64);
            ret(m, 1)
        }
        Err(e) => {
            if out != 0 {
                let code = match &e {
                    rustls::Error::InvalidCertificate(
                        CertificateError::NotValidForName
                        | CertificateError::NotValidForNameContext { .. },
                    ) => ERR_SEC_HOST_NAME_MISMATCH,
                    _ => ERR_SEC_NOT_TRUSTED,
                };
                let msg = format!("The certificate was not trusted: {e}");
                let err = error::error(m, "NSOSStatusErrorDomain", code, Some(&msg))?;
                put(out, objc::retain(err));
            }
            ret(m, 0)
        }
    }
}

fn trust_result(trust: Id) -> u32 {
    match evaluate_trust(trust) {
        Ok(()) => TRUST_UNSPECIFIED,
        Err(_) => TRUST_RECOVERABLE_FAILURE,
    }
}

fn trust_functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_SecTrustEvaluateWithError", evaluate_with_error),
        ("_SecTrustEvaluate", |m| {
            let (trust, out) = (m.x(0), m.x(1));
            if trust == 0 {
                return status(m, ERR_SEC_PARAM);
            }
            put(out, trust_result(trust));
            status(m, ERR_SEC_SUCCESS)
        }),
        ("_SecTrustGetTrustResult", |m| {
            let (trust, out) = (m.x(0), m.x(1));
            if trust == 0 {
                return status(m, ERR_SEC_PARAM);
            }
            put(out, trust_result(trust));
            status(m, ERR_SEC_SUCCESS)
        }),
        ("_SecTrustCreateWithCertificates", |m| {
            let (certs, policies, out) = (m.x(0), m.x(1), m.x(2));
            let chain = certificates_in(certs);
            if chain.is_empty() {
                return status(m, ERR_SEC_PARAM);
            }
            let trust = new_trust(m, &chain)?;
            objc::payload(trust, |t: &mut TrustData| apply_policies(t, policies));
            put(out, trust);
            status(m, ERR_SEC_SUCCESS)
        }),
        ("_SecTrustSetPolicies", |m| {
            let (trust, policies) = (m.x(0), m.x(1));
            let ok = trust != 0
                && objc::try_payload(trust, |t: &mut TrustData| apply_policies(t, policies))
                    .is_some();
            status(m, if ok { ERR_SEC_SUCCESS } else { ERR_SEC_PARAM })
        }),
        ("_SecTrustSetAnchorCertificates", |m| {
            let (trust, anchors) = (m.x(0), m.x(1));
            let anchors = certificates_in(anchors);
            let ok = trust != 0
                && objc::try_payload(trust, |t: &mut TrustData| {
                    t.anchors = anchors;
                    // Setting anchors trusts only them until told otherwise.
                    t.anchors_only = true;
                })
                .is_some();
            status(m, if ok { ERR_SEC_SUCCESS } else { ERR_SEC_PARAM })
        }),
        ("_SecTrustSetAnchorCertificatesOnly", |m| {
            let (trust, only) = (m.x(0), m.x(1) & 0xff != 0);
            let ok = trust != 0
                && objc::try_payload(trust, |t: &mut TrustData| t.anchors_only = only).is_some();
            status(m, if ok { ERR_SEC_SUCCESS } else { ERR_SEC_PARAM })
        }),
        // Evaluation always uses the current time and needs no fetching.
        ("_SecTrustSetVerifyDate", |m| status(m, ERR_SEC_SUCCESS)),
        ("_SecTrustSetNetworkFetchAllowed", |m| {
            status(m, ERR_SEC_SUCCESS)
        }),
        ("_SecTrustGetCertificateCount", |m| {
            let trust = m.x(0);
            let n = objc::try_payload(trust, |t: &mut TrustData| t.certs.len()).unwrap_or(0);
            ret(m, n as u64)
        }),
        ("_SecTrustGetCertificateAtIndex", |m| {
            let (trust, i) = (m.x(0), m.x(1) as usize);
            let c = objc::try_payload(trust, |t: &mut TrustData| t.certs.get(i).copied())
                .flatten()
                .unwrap_or(0);
            ret(m, c)
        }),
        ("_SecTrustCopyCertificateChain", |m| {
            let trust = m.x(0);
            let Some(certs) = objc::try_payload(trust, |t: &mut TrustData| t.certs.clone()) else {
                return ret(m, 0);
            };
            let a = objc::retain(collections::array(&certs));
            ret(m, a)
        }),
        ("_SecCertificateCreateWithData", |m| {
            let d = m.x(1);
            let bytes = data::bytes(m, d)?;
            // A DER certificate is a SEQUENCE.
            if bytes.first() != Some(&0x30) {
                return ret(m, 0);
            }
            ret(m, new_certificate(&bytes))
        }),
        ("_SecCertificateCopyData", |m| {
            let Some(der) = certificate_der(m.x(0)) else {
                return ret(m, 0);
            };
            let d = objc::retain(data::data(&der));
            ret(m, d)
        }),
        ("_SecPolicyCreateSSL", |m| {
            let (server, host) = (m.x(0) & 0xff != 0, m.x(1));
            let host = if host == 0 { None } else { string_value(host) };
            let p = objc::create_instance(classes().policy);
            objc::payload(p, |d: &mut PolicyData| {
                // A policy for checking servers names them; one for
                // checking clients doesn't.
                d.ssl = true;
                d.host = if server { host } else { None };
            });
            ret(m, p)
        }),
        ("_SecPolicyCreateBasicX509", |m| {
            let p = objc::create_instance(classes().policy);
            objc::payload(p, |_: &mut PolicyData| ());
            ret(m, p)
        }),
    ]
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    let mut f = context_functions();
    f.extend(trust_functions());
    f
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_chain_is_not_trusted() {
        assert!(evaluate(&[], Some("example.com"), &[], false).is_err());
    }

    #[test]
    fn garbage_is_not_trusted_by_its_own_anchor() {
        let junk = vec![0x30, 0x03, 0x02, 0x01, 0x00];
        assert!(evaluate(
            std::slice::from_ref(&junk),
            None,
            std::slice::from_ref(&junk),
            true
        )
        .is_err());
    }

    #[test]
    fn failures_map_to_secure_transport_statuses() {
        assert_eq!(
            failure_status(&rustls::Error::InvalidCertificate(
                CertificateError::UnknownIssuer
            )),
            ERR_SSL_X_CERT_CHAIN_INVALID
        );
        assert_eq!(
            failure_status(&rustls::Error::General("x".into())),
            ERR_SSL_PROTOCOL
        );
    }
}
