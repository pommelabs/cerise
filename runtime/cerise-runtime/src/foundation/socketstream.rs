//! Socket streams: `CFStreamCreatePairWithSocketToHost` and the
//! `NSInputStream` and `NSOutputStream` it makes, after Apple's CFStream and
//! Stream Programming Guide documentation. WebSocket libraries such as
//! SocketRocket (React Native's connection to Metro) use them.
//!
//! The pair shares one TCP connection to the host. Opening either stream
//! connects on a background thread. Streams scheduled on a run loop then
//! hear `stream:handleEvent:` there, as on iOS:
//! `NSStreamEventOpenCompleted` once connected, `HasSpaceAvailable` for
//! the output stream whenever it can be written, `HasBytesAvailable` for
//! the input stream whenever unread bytes are waiting, and
//! `EndEncountered` or `ErrorOccurred` when the connection ends. Writes
//! go straight to the socket; reads take what the background thread has
//! received. TLS (`NSStreamSocketSecurityLevelKey`) is not supported yet:
//! the stream fails with an error instead of sending plain text.

use std::collections::VecDeque;
use std::net::SocketAddr;
use std::sync::{Arc, Condvar, Mutex};

use cerise_abi::{HostFn, Machine, Result};

use super::{ret, string, string_value};
use crate::host::net::{Family, Kind, Socket};
use crate::objc::{self, Class, Id, Payload};

// NSStreamStatus.
const NOT_OPEN: u64 = 0;
const OPENING: u64 = 1;
const OPEN: u64 = 2;
const AT_END: u64 = 5;
const CLOSED: u64 = 6;
const ERROR: u64 = 7;

// NSStreamEvent.
const OPEN_COMPLETED: u64 = 1;
const HAS_BYTES: u64 = 2;
const HAS_SPACE: u64 = 4;
const ERROR_OCCURRED: u64 = 8;
const END_ENCOUNTERED: u64 = 16;

/// The connection both streams of a pair share.
struct Conn {
    host: String,
    port: u16,
    state: Mutex<ConnState>,
    connected: Condvar,
}

#[derive(Default)]
struct ConnState {
    started: bool,
    socket: Option<Arc<dyn Socket>>,
    /// Received and not yet read.
    received: VecDeque<u8>,
    /// The peer closed its side.
    ended: bool,
    /// The connection failed: errno-style code and message.
    error: Option<(i64, String)>,
    /// The input stream has been told about the bytes waiting.
    bytes_signalled: bool,
    streams: [Side; 2],
}

/// One stream's view: whether it's open, and where its events go.
#[derive(Default)]
struct Side {
    obj: Id,
    opened: bool,
    closed: bool,
    /// The run loop it's scheduled on, if any.
    run_loop: Option<Arc<super::runloop::Loop>>,
    told_open: bool,
}

const INPUT: usize = 0;
const OUTPUT: usize = 1;

#[derive(Default)]
struct StreamData {
    conn: Option<Arc<Conn>>,
    side: usize,
    delegate: Id,
    properties: Vec<(String, Id)>,
}

impl Payload for StreamData {
    fn references(&self) -> Vec<Id> {
        self.properties.iter().map(|(_, v)| *v).collect()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

fn data_of(obj: Id) -> Option<(Arc<Conn>, usize)> {
    objc::try_payload(obj, |d: &mut StreamData| {
        d.conn.clone().map(|c| (c, d.side))
    })
    .flatten()
}

impl Conn {
    /// Tells stream `side` about `event` on its run loop, if it's scheduled
    /// on one and still open.
    fn post(self: &Arc<Self>, side: usize, event: u64) {
        let (obj, rl) = {
            let st = self.state.lock().unwrap();
            let s = &st.streams[side];
            let Some(rl) = s.run_loop.clone() else {
                return;
            };
            if !s.opened || s.closed {
                return;
            }
            (s.obj, rl)
        };
        let conn = self.clone();
        let job: crate::dispatch::HostJob = Box::new(move |m| {
            // Closed while the event waited: it's dropped, as on iOS.
            if conn.state.lock().unwrap().streams[side].closed {
                return Ok(());
            }
            let delegate = objc::payload(obj, |d: &mut StreamData| d.delegate);
            objc::send_if_responds(m, delegate, "stream:handleEvent:", &[obj, event])?;
            Ok(())
        });
        // Posted from the connection's thread, which isn't one of the
        // app's, through the handle taken when the stream was scheduled.
        super::runloop::perform_host_on(&rl, job);
    }

    /// Opens the connection, once, on a background thread, then reads from
    /// it until it ends.
    fn start(self: &Arc<Self>) {
        if std::mem::replace(&mut self.state.lock().unwrap().started, true) {
            return;
        }
        let conn = self.clone();
        std::thread::spawn(move || conn.run());
    }

    fn run(self: &Arc<Self>) {
        let socket = match self.connect() {
            Ok(s) => s,
            Err(e) => return self.fail(&e),
        };
        let socket: Arc<dyn Socket> = Arc::from(socket);
        self.state.lock().unwrap().socket = Some(socket.clone());
        self.connected.notify_all();
        for side in [INPUT, OUTPUT] {
            self.tell_open(side);
        }
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            match socket.recv_from(&mut buf, false) {
                Ok((0, _)) => {
                    let tell = {
                        let mut st = self.state.lock().unwrap();
                        st.ended = true;
                        st.received.is_empty()
                    };
                    // With bytes still unread, the end is told once they're
                    // read (see `read`).
                    if tell {
                        self.post(INPUT, END_ENCOUNTERED);
                    }
                    return;
                }
                Ok((n, _)) => {
                    let tell = {
                        let mut st = self.state.lock().unwrap();
                        if st.streams[INPUT].closed {
                            return;
                        }
                        st.received.extend(&buf[..n]);
                        !std::mem::replace(&mut st.bytes_signalled, true)
                    };
                    if tell {
                        self.post(INPUT, HAS_BYTES);
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(e) => {
                    // Closing the streams shuts the socket down, which ends
                    // the read; that is not an error.
                    if self.state.lock().unwrap().streams.iter().all(|s| s.closed) {
                        return;
                    }
                    return self.fail(&e);
                }
            }
        }
    }

    fn connect(&self) -> std::io::Result<Box<dyn Socket>> {
        let net = crate::host::current().network();
        let addrs: Vec<SocketAddr> = match self.host.parse::<std::net::IpAddr>() {
            Ok(ip) => vec![SocketAddr::new(ip, self.port)],
            Err(_) => net.resolve(&self.host, self.port)?,
        };
        let mut last = std::io::Error::new(std::io::ErrorKind::NotFound, "no address");
        for a in addrs {
            let family = if a.is_ipv4() { Family::V4 } else { Family::V6 };
            let s = net.socket(family, Kind::Stream)?;
            match s.connect(&a) {
                Ok(()) => {
                    let _ = s.set_option(crate::host::net::Opt::NoDelay, 1);
                    return Ok(s);
                }
                Err(e) => last = e,
            }
        }
        Err(last)
    }

    /// Tells `side` it's open, once it has been opened and connected.
    fn tell_open(self: &Arc<Self>, side: usize) {
        let ready = {
            let mut st = self.state.lock().unwrap();
            let connected = st.socket.is_some();
            let s = &mut st.streams[side];
            if s.opened && connected && !s.told_open {
                s.told_open = true;
                true
            } else {
                false
            }
        };
        if ready {
            self.post(side, OPEN_COMPLETED);
            if side == OUTPUT {
                self.post(OUTPUT, HAS_SPACE);
            }
        }
    }

    fn fail(self: &Arc<Self>, e: &std::io::Error) {
        let code = e.raw_os_error().map_or(57, i64::from); // ENOTCONN
        self.state.lock().unwrap().error = Some((code, e.to_string()));
        self.connected.notify_all();
        for side in [INPUT, OUTPUT] {
            self.post(side, ERROR_OCCURRED);
        }
    }
}

/// `void CFStreamCreatePairWithSocketToHost(CFAllocatorRef,
/// CFStringRef host, UInt32 port, CFReadStreamRef *, CFWriteStreamRef *)`.
fn create_pair(m: &mut dyn Machine) -> Result<()> {
    let (host, port, read_out, write_out) = (m.x(1), m.x(2) as u16, m.x(3), m.x(4));
    let conn = Arc::new(Conn {
        host: string_value(host).unwrap_or_default(),
        port,
        state: Mutex::new(ConnState::default()),
        connected: Condvar::new(),
    });
    let (input_cls, output_cls) = classes();
    let input = objc::create_instance(input_cls);
    let output = objc::create_instance(output_cls);
    for (obj, side) in [(input, INPUT), (output, OUTPUT)] {
        objc::payload(obj, |d: &mut StreamData| {
            d.conn = Some(conn.clone());
            d.side = side;
        });
        conn.state.lock().unwrap().streams[side].obj = obj;
    }
    // The caller owns both (Create rule); release what it didn't ask for.
    if read_out != 0 {
        // SAFETY: the caller passes room for a CFReadStreamRef.
        unsafe { crate::mem::write(read_out, input) };
    } else {
        objc::release(m, input)?;
    }
    if write_out != 0 {
        // SAFETY: the caller passes room for a CFWriteStreamRef.
        unsafe { crate::mem::write(write_out, output) };
    } else {
        objc::release(m, output)?;
    }
    Ok(())
}

fn status(conn: &Conn, side: usize) -> u64 {
    let st = conn.state.lock().unwrap();
    let s = &st.streams[side];
    if s.closed {
        CLOSED
    } else if !s.opened {
        NOT_OPEN
    } else if st.error.is_some() {
        ERROR
    } else if st.socket.is_none() {
        OPENING
    } else if side == INPUT && st.ended && st.received.is_empty() {
        AT_END
    } else {
        OPEN
    }
}

fn stream_open(m: &mut dyn Machine) -> Result<()> {
    if let Some((conn, side)) = data_of(m.x(0)) {
        conn.state.lock().unwrap().streams[side].opened = true;
        conn.start();
        conn.tell_open(side);
    }
    Ok(())
}

fn stream_close(m: &mut dyn Machine) -> Result<()> {
    if let Some((conn, side)) = data_of(m.x(0)) {
        let socket = {
            let mut st = conn.state.lock().unwrap();
            st.streams[side].closed = true;
            st.socket.clone()
        };
        if let Some(s) = socket {
            let how = if side == INPUT {
                std::net::Shutdown::Read
            } else {
                std::net::Shutdown::Write
            };
            let _ = s.shutdown(how);
        }
    }
    Ok(())
}

fn stream_status(m: &mut dyn Machine) -> Result<()> {
    let s = data_of(m.x(0)).map_or(NOT_OPEN, |(c, side)| status(&c, side));
    ret(m, s)
}

fn stream_error(m: &mut dyn Machine) -> Result<()> {
    let error = data_of(m.x(0)).and_then(|(c, _)| c.state.lock().unwrap().error.clone());
    let Some((code, message)) = error else {
        return ret(m, 0);
    };
    let info =
        super::collections::dictionary(m, &[(string("NSLocalizedDescription"), string(&message))])?;
    let cls = objc::class_named("NSError").unwrap_or(0);
    let err = objc::send(
        m,
        cls,
        "errorWithDomain:code:userInfo:",
        &[string("NSPOSIXErrorDomain"), code as u64, info],
    )?;
    ret(m, err)
}

fn schedule(m: &mut dyn Machine) -> Result<()> {
    let (obj, rl) = (m.x(0), m.x(2));
    if let Some((conn, side)) = data_of(obj) {
        let handle = super::runloop::handle(rl)?;
        conn.state.lock().unwrap().streams[side].run_loop = Some(handle);
        // Events that came before it was scheduled are told now.
        conn.tell_open(side);
        if side == INPUT {
            let tell = {
                let mut st = conn.state.lock().unwrap();
                !st.received.is_empty() && !std::mem::replace(&mut st.bytes_signalled, true)
            };
            if tell {
                conn.post(INPUT, HAS_BYTES);
            }
        }
    }
    Ok(())
}

fn unschedule(m: &mut dyn Machine) -> Result<()> {
    if let Some((conn, side)) = data_of(m.x(0)) {
        conn.state.lock().unwrap().streams[side].run_loop = None;
    }
    Ok(())
}

fn set_delegate(m: &mut dyn Machine) -> Result<()> {
    let (obj, delegate) = (m.x(0), m.x(2));
    // Unretained, as NSStream's delegate is.
    objc::payload(obj, |d: &mut StreamData| d.delegate = delegate);
    Ok(())
}

fn delegate(m: &mut dyn Machine) -> Result<()> {
    let d = objc::payload(m.x(0), |d: &mut StreamData| d.delegate);
    ret(m, d)
}

/// Properties are kept and read back. Asking for TLS fails the stream,
/// since it would otherwise talk plain text to a TLS server.
fn set_property(m: &mut dyn Machine) -> Result<()> {
    let (obj, value, key) = (m.x(0), m.x(2), m.x(3));
    let key = string_value(key).unwrap_or_default();
    if key == "NSStreamSocketSecurityLevelKey" || key == "kCFStreamPropertySSLSettings" {
        let none = string_value(value).is_some_and(|v| v == "NSStreamSocketSecurityLevelNone");
        if !none {
            if let Some((conn, _)) = data_of(obj) {
                let e = std::io::Error::new(
                    std::io::ErrorKind::Unsupported,
                    "TLS socket streams are not supported",
                );
                conn.fail(&e);
            }
        }
    }
    objc::retain(value);
    let old = objc::payload(obj, |d: &mut StreamData| {
        match d.properties.iter_mut().find(|(k, _)| *k == key) {
            Some((_, v)) => std::mem::replace(v, value),
            None => {
                d.properties.push((key, value));
                0
            }
        }
    });
    objc::release(m, old)?;
    ret(m, 1)
}

fn property(m: &mut dyn Machine) -> Result<()> {
    let (obj, key) = (m.x(0), m.x(2));
    let key = string_value(key).unwrap_or_default();
    let v = objc::payload(obj, |d: &mut StreamData| {
        d.properties
            .iter()
            .find(|(k, _)| *k == key)
            .map_or(0, |(_, v)| *v)
    });
    ret(m, v)
}

/// `read:maxLength:`: what has arrived, without waiting; 0 at the end, -1
/// on an error.
fn read(m: &mut dyn Machine) -> Result<()> {
    let (obj, buf, max) = (m.x(0), m.x(2), m.x(3) as usize);
    let Some((conn, _)) = data_of(obj) else {
        return ret(m, u64::MAX);
    };
    let (bytes, more, end) = {
        let mut st = conn.state.lock().unwrap();
        if st.error.is_some() {
            drop(st);
            return ret(m, u64::MAX);
        }
        let n = max.min(st.received.len());
        let bytes: Vec<u8> = st.received.drain(..n).collect();
        let more = !st.received.is_empty();
        st.bytes_signalled = more;
        (bytes, more, st.ended && !more)
    };
    // SAFETY: the caller's buffer holds `max` bytes, and this is no more.
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), buf as *mut u8, bytes.len()) };
    if more {
        conn.post(INPUT, HAS_BYTES);
    } else if end && !bytes.is_empty() {
        conn.post(INPUT, END_ENCOUNTERED);
    }
    ret(m, bytes.len() as u64)
}

fn has_bytes(m: &mut dyn Machine) -> Result<()> {
    let has = data_of(m.x(0)).is_some_and(|(c, _)| !c.state.lock().unwrap().received.is_empty());
    ret(m, has as u64)
}

/// `write:maxLength:`: sends on the socket, waiting for it to connect.
fn write(m: &mut dyn Machine) -> Result<()> {
    let (obj, buf, len) = (m.x(0), m.x(2), m.x(3) as usize);
    let Some((conn, _)) = data_of(obj) else {
        return ret(m, u64::MAX);
    };
    let socket = {
        let mut st = conn.state.lock().unwrap();
        while st.socket.is_none() && st.error.is_none() && st.started {
            st = conn.connected.wait(st).unwrap();
        }
        st.socket.clone()
    };
    let Some(socket) = socket else {
        return ret(m, u64::MAX);
    };
    // SAFETY: the caller's buffer holds `len` bytes.
    let bytes = unsafe { std::slice::from_raw_parts(buf as *const u8, len) };
    match socket.send_to(bytes, None) {
        Ok(n) => {
            conn.post(OUTPUT, HAS_SPACE);
            ret(m, n as u64)
        }
        Err(e) => {
            conn.fail(&e);
            ret(m, u64::MAX)
        }
    }
}

fn has_space(m: &mut dyn Machine) -> Result<()> {
    let ok = data_of(m.x(0)).is_some_and(|(c, _)| {
        let st = c.state.lock().unwrap();
        st.socket.is_some() && st.error.is_none()
    });
    ret(m, ok as u64)
}

crate::process_local! {
    static CLASSES: crate::process::Cell<(Class, Class)> = const { crate::process::Cell::new((0, 0)) };
}

fn classes() -> (Class, Class) {
    CLASSES.with(|c| c.get())
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_method as im, define_class};
    let stream = objc::class_named("NSStream")
        .unwrap_or_else(|| define_class("NSStream", Some(nsobject), false));
    let input = objc::class_named("NSInputStream")
        .unwrap_or_else(|| define_class("NSInputStream", Some(stream), false));
    let output = objc::class_named("NSOutputStream")
        .unwrap_or_else(|| define_class("NSOutputStream", Some(stream), false));
    let socket_input = define_class("_CeriseSocketInputStream", Some(input), true);
    let socket_output = define_class("_CeriseSocketOutputStream", Some(output), true);
    for cls in [socket_input, socket_output] {
        for (sel, f) in [
            ("open", stream_open as HostFn),
            ("close", stream_close),
            ("streamStatus", stream_status),
            ("streamError", stream_error),
            ("scheduleInRunLoop:forMode:", schedule),
            ("removeFromRunLoop:forMode:", unschedule),
            ("setDelegate:", set_delegate),
            ("delegate", delegate),
            ("setProperty:forKey:", set_property),
            ("propertyForKey:", property),
        ] {
            im(cls, sel, f);
        }
    }
    im(socket_input, "read:maxLength:", read);
    im(socket_input, "hasBytesAvailable", has_bytes);
    im(socket_input, "getBuffer:length:", |m| ret(m, 0));
    im(socket_output, "write:maxLength:", write);
    im(socket_output, "hasSpaceAvailable", has_space);
    CLASSES.with(|c| c.set((socket_input, socket_output)));
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![("_CFStreamCreatePairWithSocketToHost", create_pair)]
}
