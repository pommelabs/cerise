//! CFStreamCreatePairWithSocketToHost and its streams, used the way
//! SocketRocket uses them, against a host TCP listener.

use std::io::{Read, Write};

use cerise_abi::{Machine, Result, Trap};
use cerise_runtime::{exports, foundation, objc};

/// A machine that can only call host functions.
#[derive(Default)]
struct HostOnly {
    x: [u64; 31],
    d: [f64; 32],
    tail: Option<u64>,
}

impl Machine for HostOnly {
    fn x(&self, i: usize) -> u64 {
        self.x[i]
    }
    fn set_x(&mut self, i: usize, v: u64) {
        self.x[i] = v;
    }
    fn d(&self, i: usize) -> f64 {
        self.d[i]
    }
    fn set_d(&mut self, i: usize, v: f64) {
        self.d[i] = v;
    }
    fn sp(&self) -> u64 {
        0
    }
    fn call(&mut self, mut addr: u64, x: &[u64], d: &[f64]) -> Result<()> {
        self.x[..x.len()].copy_from_slice(x);
        self.d[..d.len()].copy_from_slice(d);
        loop {
            let (f, _) = cerise_abi::lookup(addr)
                .ok_or(Trap::Crash(format!("not a host function: {addr:#x}")))?;
            let saved = self.tail.take();
            f(self)?;
            match std::mem::replace(&mut self.tail, saved) {
                Some(next) => addr = next,
                None => return Ok(()),
            }
        }
    }
    fn tail_call(&mut self, addr: u64) {
        self.tail = Some(addr);
    }
}

fn call(m: &mut dyn Machine, symbol: &str, x: &[u64]) -> u64 {
    let addr = exports::lookup(symbol).unwrap().address();
    m.call(addr, x, &[]).unwrap();
    m.x(0)
}

#[test]
fn a_stream_pair_talks_to_a_tcp_server() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = std::thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        let mut buf = [0u8; 4];
        s.read_exact(&mut buf).unwrap();
        assert_eq!(&buf, b"ping");
        s.write_all(b"pong").unwrap();
    });

    cerise_runtime::setup();
    let m = &mut HostOnly::default();
    let out = vec![0u64; 2].leak();
    let (read_at, write_at) = (out.as_ptr() as u64, out.as_ptr() as u64 + 8);
    let host = foundation::string("127.0.0.1");
    call(
        m,
        "_CFStreamCreatePairWithSocketToHost",
        &[0, host, u64::from(port), read_at, write_at],
    );
    let (input, output) = (out[0], out[1]);
    assert!(input != 0 && output != 0);
    // NSStreamStatusNotOpen, then open.
    assert_eq!(objc::send(m, input, "streamStatus", &[]).unwrap(), 0);
    objc::send(m, input, "open", &[]).unwrap();
    objc::send(m, output, "open", &[]).unwrap();

    let msg = b"ping";
    let n = objc::send(m, output, "write:maxLength:", &[msg.as_ptr() as u64, 4]).unwrap();
    assert_eq!(n, 4);
    assert_eq!(objc::send(m, output, "streamStatus", &[]).unwrap(), 2);

    let mut got = Vec::new();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let mut buf = [0u8; 16];
    while got.len() < 4 && std::time::Instant::now() < deadline {
        let n = objc::send(m, input, "read:maxLength:", &[buf.as_mut_ptr() as u64, 16]).unwrap();
        got.extend_from_slice(&buf[..n as usize]);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(got, b"pong");
    server.join().unwrap();

    // The server closed: the input stream reaches NSStreamStatusAtEnd.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while objc::send(m, input, "streamStatus", &[]).unwrap() != 5 {
        assert!(
            std::time::Instant::now() < deadline,
            "never reached the end"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    objc::send(m, input, "close", &[]).unwrap();
    objc::send(m, output, "close", &[]).unwrap();
    assert_eq!(objc::send(m, input, "streamStatus", &[]).unwrap(), 6);
}

#[test]
fn a_refused_connection_is_an_error() {
    // A port nothing listens on.
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    cerise_runtime::setup();
    let m = &mut HostOnly::default();
    let out = vec![0u64; 2].leak();
    let host = foundation::string("127.0.0.1");
    call(
        m,
        "_CFStreamCreatePairWithSocketToHost",
        &[
            0,
            host,
            u64::from(port),
            out.as_ptr() as u64,
            out.as_ptr() as u64 + 8,
        ],
    );
    let input = out[0];
    objc::send(m, input, "open", &[]).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    // NSStreamStatusError.
    while objc::send(m, input, "streamStatus", &[]).unwrap() != 7 {
        assert!(std::time::Instant::now() < deadline, "never failed");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_ne!(objc::send(m, input, "streamError", &[]).unwrap(), 0);
}
