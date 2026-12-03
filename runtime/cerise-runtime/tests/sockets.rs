//! BSD sockets and getaddrinfo, called the way app code calls them, against
//! a host TCP listener.

use std::io::{Read, Write};

use cerise_abi::{Machine, Result, Trap};
use cerise_runtime::exports;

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

fn cstr(s: &str) -> u64 {
    let mut v = s.as_bytes().to_vec();
    v.push(0);
    v.leak().as_ptr() as u64
}

#[test]
fn tcp_round_trip_through_getaddrinfo() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = std::thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        let mut buf = [0u8; 4];
        s.read_exact(&mut buf).unwrap();
        assert_eq!(&buf, b"ping");
        s.write_all(b"pong").unwrap();
    });

    let m = &mut HostOnly::default();
    // struct addrinfo hints = { .ai_family = AF_INET, .ai_socktype = SOCK_STREAM };
    let hints = vec![0u8; 48].leak();
    hints[4] = 2;
    hints[8] = 1;
    let res = Box::leak(Box::new(0u64));
    let service = cstr(&port.to_string());
    let r = call(
        m,
        "_getaddrinfo",
        &[
            cstr("127.0.0.1"),
            service,
            hints.as_ptr() as u64,
            res as *mut u64 as u64,
        ],
    );
    assert_eq!(r, 0);
    let ai = *res;
    // SAFETY: an addrinfo from getaddrinfo, in Darwin's layout.
    let (family, socktype, addrlen, addr, next) = unsafe {
        (
            *((ai + 4) as *const i32),
            *((ai + 8) as *const i32),
            *((ai + 16) as *const u32),
            *((ai + 32) as *const u64),
            *((ai + 40) as *const u64),
        )
    };
    assert_eq!((family, socktype, addrlen, next), (2, 1, 16, 0));
    // sockaddr_in: sin_len 16, AF_INET, the port big-endian.
    let sa = unsafe { std::slice::from_raw_parts(addr as *const u8, 16) };
    assert_eq!(&sa[..4], &[16, 2, (port >> 8) as u8, port as u8]);

    let fd = call(m, "_socket", &[2, 1, 0]) as i32;
    assert!(fd > 2);
    assert_eq!(call(m, "_connect", &[fd as u64, addr, addrlen as u64]), 0);
    let ping = b"ping";
    assert_eq!(
        call(m, "_send", &[fd as u64, ping.as_ptr() as u64, 4, 0]),
        4
    );

    // struct pollfd { int fd; short events = POLLIN; short revents; }
    let pfd = vec![0u8; 8].leak();
    pfd[..4].copy_from_slice(&fd.to_ne_bytes());
    pfd[4] = 1;
    assert_eq!(call(m, "_poll", &[pfd.as_ptr() as u64, 1, 5000]), 1);
    assert_eq!(pfd[6] & 1, 1);

    let buf = vec![0u8; 16].leak();
    assert_eq!(call(m, "_read", &[fd as u64, buf.as_ptr() as u64, 4]), 4);
    assert_eq!(&buf[..4], b"pong");
    assert_eq!(call(m, "_close", &[fd as u64]), 0);
    call(m, "_freeaddrinfo", &[ai]);
    server.join().unwrap();
}

#[test]
fn refused_and_unknown_names() {
    let m = &mut HostOnly::default();
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let fd = call(m, "_socket", &[2, 1, 0]);
    let mut sa = vec![16u8, 2];
    sa.extend_from_slice(&port.to_be_bytes());
    sa.extend_from_slice(&[127, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(
        call(m, "_connect", &[fd, sa.leak().as_ptr() as u64, 16]) as i64,
        -1
    );
    call(m, "_close", &[fd]);
    // AI_NUMERICHOST with a name: EAI_NONAME (8).
    let hints = vec![0u8; 48].leak();
    hints[0] = 4;
    let res = Box::leak(Box::new(0u64));
    let r = call(
        m,
        "_getaddrinfo",
        &[
            cstr("example.invalid"),
            0,
            hints.as_ptr() as u64,
            res as *mut u64 as u64,
        ],
    );
    assert_eq!(r, 8);
}
