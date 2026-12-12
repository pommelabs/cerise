//! Sockets and name lookup for the host: what libSystem's BSD sockets
//! and `getaddrinfo` run on.
//!
//! The runtime keeps the app's side (descriptor numbers, Darwin's
//! `sockaddr` layouts and `errno` values, `poll`, `select` and `kqueue`)
//! and asks the host for plain TCP and UDP sockets. [`StdNetwork`] makes
//! them with `socket2` and looks names up with the host's resolver. A
//! host that can't open sockets (a browser) can refuse them, and URL
//! loading still works through [`Http`](super::http::Http).

use std::io;
#[cfg(not(target_arch = "wasm32"))]
use std::mem::MaybeUninit;
use std::net::{Shutdown, SocketAddr, ToSocketAddrs};
use std::time::Duration;

/// An address family.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    V4,
    V6,
}

/// A socket type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// TCP.
    Stream,
    /// UDP.
    Datagram,
}

/// A socket option the runtime sets or reads, as an integer (0 or 1 for
/// switches).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opt {
    ReuseAddress,
    KeepAlive,
    Broadcast,
    SendBuffer,
    ReceiveBuffer,
    NoDelay,
    V6Only,
}

/// An open socket. Every call may come from any thread, and several at
/// once: a blocking `recv` on one thread doesn't stop `send` on another.
pub trait Socket: Send + Sync {
    fn kind(&self) -> io::Result<Kind>;
    /// Connects, or on a non-blocking socket starts connecting and fails
    /// with `WouldBlock` or the host's "in progress" error.
    fn connect(&self, addr: &SocketAddr) -> io::Result<()>;
    fn bind(&self, addr: &SocketAddr) -> io::Result<()>;
    fn listen(&self, backlog: i32) -> io::Result<()>;
    fn accept(&self) -> io::Result<(Box<dyn Socket>, Option<SocketAddr>)>;
    /// Reads into `buf`, leaving the data queued when `peek` is set, and
    /// gives the sender's address where there is one.
    fn recv_from(&self, buf: &mut [u8], peek: bool) -> io::Result<(usize, Option<SocketAddr>)>;
    /// Sends `bytes`, to `to` or to the connected peer.
    fn send_to(&self, bytes: &[u8], to: Option<&SocketAddr>) -> io::Result<usize>;
    fn shutdown(&self, how: Shutdown) -> io::Result<()>;
    fn local_addr(&self) -> io::Result<Option<SocketAddr>>;
    fn peer_addr(&self) -> io::Result<Option<SocketAddr>>;
    /// The pending error (`SO_ERROR`), cleared.
    fn take_error(&self) -> io::Result<Option<io::Error>>;
    fn set_nonblocking(&self, on: bool) -> io::Result<()>;
    fn set_option(&self, opt: Opt, value: i32) -> io::Result<()>;
    fn option(&self, opt: Opt) -> io::Result<i32>;
    /// `SO_RCVTIMEO` (`read`) or `SO_SNDTIMEO`; `None` waits forever.
    fn set_timeout(&self, read: bool, timeout: Option<Duration>) -> io::Result<()>;
    /// Another handle on the same socket.
    fn try_clone(&self) -> io::Result<Box<dyn Socket>>;
}

/// The host's network.
pub trait Network: Send + Sync {
    #[cfg(not(target_arch = "wasm32"))]
    fn socket(&self, family: Family, kind: Kind) -> io::Result<Box<dyn Socket>> {
        use socket2::{Domain, Type};
        let domain = match family {
            Family::V4 => Domain::IPV4,
            Family::V6 => Domain::IPV6,
        };
        let ty = match kind {
            Kind::Stream => Type::STREAM,
            Kind::Datagram => Type::DGRAM,
        };
        Ok(Box::new(socket2::Socket::new(domain, ty, None)?))
    }

    /// A browser has no sockets: the app sees the network as down.
    #[cfg(target_arch = "wasm32")]
    fn socket(&self, _family: Family, _kind: Kind) -> io::Result<Box<dyn Socket>> {
        Err(io::ErrorKind::NetworkDown.into())
    }

    /// The addresses `host` has, with `port`, by the host's resolver.
    /// `host` is a name, not an address in numbers: the runtime parses
    /// those itself.
    fn resolve(&self, host: &str, port: u16) -> io::Result<Vec<SocketAddr>> {
        Ok((host, port).to_socket_addrs()?.collect())
    }
}

/// [`Network`] on the host's own sockets and resolver.
#[derive(Debug, Default, Clone, Copy)]
pub struct StdNetwork;

impl Network for StdNetwork {}

#[cfg(not(target_arch = "wasm32"))]
fn uninit(buf: &mut [u8]) -> &mut [MaybeUninit<u8>] {
    // SAFETY: initialized bytes are valid `MaybeUninit`s, and the socket
    // only writes to them.
    unsafe { &mut *(buf as *mut [u8] as *mut [MaybeUninit<u8>]) }
}

#[cfg(not(target_arch = "wasm32"))]
impl Socket for socket2::Socket {
    fn kind(&self) -> io::Result<Kind> {
        Ok(if self.r#type()? == socket2::Type::DGRAM {
            Kind::Datagram
        } else {
            Kind::Stream
        })
    }
    fn connect(&self, addr: &SocketAddr) -> io::Result<()> {
        socket2::Socket::connect(self, &(*addr).into())
    }
    fn bind(&self, addr: &SocketAddr) -> io::Result<()> {
        socket2::Socket::bind(self, &(*addr).into())
    }
    fn listen(&self, backlog: i32) -> io::Result<()> {
        socket2::Socket::listen(self, backlog)
    }
    fn accept(&self) -> io::Result<(Box<dyn Socket>, Option<SocketAddr>)> {
        let (s, a) = socket2::Socket::accept(self)?;
        Ok((Box::new(s), a.as_socket()))
    }
    fn recv_from(&self, buf: &mut [u8], peek: bool) -> io::Result<(usize, Option<SocketAddr>)> {
        let (n, a) = if peek {
            self.peek_from(uninit(buf))?
        } else {
            socket2::Socket::recv_from(self, uninit(buf))?
        };
        Ok((n, a.as_socket()))
    }
    fn send_to(&self, bytes: &[u8], to: Option<&SocketAddr>) -> io::Result<usize> {
        match to {
            Some(a) => socket2::Socket::send_to(self, bytes, &(*a).into()),
            None => self.send(bytes),
        }
    }
    fn shutdown(&self, how: Shutdown) -> io::Result<()> {
        socket2::Socket::shutdown(self, how)
    }
    fn local_addr(&self) -> io::Result<Option<SocketAddr>> {
        Ok(socket2::Socket::local_addr(self)?.as_socket())
    }
    fn peer_addr(&self) -> io::Result<Option<SocketAddr>> {
        Ok(socket2::Socket::peer_addr(self)?.as_socket())
    }
    fn take_error(&self) -> io::Result<Option<io::Error>> {
        socket2::Socket::take_error(self)
    }
    fn set_nonblocking(&self, on: bool) -> io::Result<()> {
        socket2::Socket::set_nonblocking(self, on)
    }
    fn set_option(&self, opt: Opt, value: i32) -> io::Result<()> {
        let on = value != 0;
        let size = value.max(0) as usize;
        match opt {
            Opt::ReuseAddress => self.set_reuse_address(on),
            Opt::KeepAlive => self.set_keepalive(on),
            Opt::Broadcast => self.set_broadcast(on),
            Opt::SendBuffer => self.set_send_buffer_size(size),
            Opt::ReceiveBuffer => self.set_recv_buffer_size(size),
            Opt::NoDelay => self.set_tcp_nodelay(on),
            Opt::V6Only => self.set_only_v6(on),
        }
    }
    fn option(&self, opt: Opt) -> io::Result<i32> {
        Ok(match opt {
            Opt::ReuseAddress => self.reuse_address()? as i32,
            Opt::KeepAlive => self.keepalive()? as i32,
            Opt::Broadcast => self.broadcast()? as i32,
            Opt::SendBuffer => self.send_buffer_size()? as i32,
            Opt::ReceiveBuffer => self.recv_buffer_size()? as i32,
            Opt::NoDelay => self.tcp_nodelay()? as i32,
            Opt::V6Only => self.only_v6()? as i32,
        })
    }
    fn set_timeout(&self, read: bool, timeout: Option<Duration>) -> io::Result<()> {
        if read {
            self.set_read_timeout(timeout)
        } else {
            self.set_write_timeout(timeout)
        }
    }
    fn try_clone(&self) -> io::Result<Box<dyn Socket>> {
        Ok(Box::new(socket2::Socket::try_clone(self)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tcp_round_trip() {
        let net = StdNetwork;
        let server = net.socket(Family::V4, Kind::Stream).unwrap();
        server.bind(&"127.0.0.1:0".parse().unwrap()).unwrap();
        server.listen(1).unwrap();
        let at = server.local_addr().unwrap().unwrap();
        let client = net.socket(Family::V4, Kind::Stream).unwrap();
        client.connect(&at).unwrap();
        let (conn, from) = server.accept().unwrap();
        assert_eq!(from, client.local_addr().unwrap());
        assert_eq!(client.send_to(b"hi", None).unwrap(), 2);
        let mut buf = [0u8; 4];
        assert_eq!(conn.recv_from(&mut buf, true).unwrap().0, 2);
        assert_eq!(conn.recv_from(&mut buf, false).unwrap().0, 2);
        assert_eq!(&buf[..2], b"hi");
        client.set_option(Opt::NoDelay, 1).unwrap();
        assert_eq!(client.option(Opt::NoDelay).unwrap(), 1);
        assert_eq!(client.kind().unwrap(), Kind::Stream);
    }

    #[test]
    fn localhost_resolves() {
        let addrs = StdNetwork.resolve("localhost", 80).unwrap();
        assert!(addrs.iter().all(|a| a.port() == 80 && a.ip().is_loopback()));
    }
}
