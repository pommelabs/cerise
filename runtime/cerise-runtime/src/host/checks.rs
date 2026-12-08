//! Checks a host's implementation against what the runtime relies on.
//!
//! A port runs [`all`] on its own [`Host`] (in a test, or from a debug
//! menu on the device) and gets a [`Report`] of what passed, what failed
//! and why, and what was skipped because the host doesn't offer it. The
//! standard library's host passes them all; see this module's tests.
//!
//! ```no_run
//! # use cerise_runtime::host::{self, checks};
//! let report = checks::all(host::current(), &std::env::temp_dir());
//! print!("{report}");
//! assert!(report.passed());
//! ```

use std::fmt;
use std::io::{self, Read, Write};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::files::{Kind, OpenOptions};
use super::http::{Cancel, Event, Request};
use super::net::{Family, Kind as SocketKind};
use super::{Environment, Files, Host, Http, Network, Platform};

/// How one check went.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Passed,
    Failed(String),
    /// The host doesn't offer this (such as symlinks on Windows without
    /// Developer Mode); apps that need it won't work there.
    Skipped(String),
}

/// One check and how it went.
#[derive(Debug, Clone)]
pub struct Check {
    /// `files`, `network`, `http`, `platform` or `environment`.
    pub area: &'static str,
    pub name: &'static str,
    pub outcome: Outcome,
}

/// The checks that ran, in order.
#[derive(Debug, Clone, Default)]
pub struct Report {
    pub checks: Vec<Check>,
}

impl Report {
    /// Whether nothing failed.
    pub fn passed(&self) -> bool {
        self.failures().next().is_none()
    }

    pub fn failures(&self) -> impl Iterator<Item = &Check> {
        self.checks
            .iter()
            .filter(|c| matches!(c.outcome, Outcome::Failed(_)))
    }

    fn run(
        &mut self,
        area: &'static str,
        name: &'static str,
        f: impl FnOnce() -> Result<(), Fail>,
    ) {
        let outcome = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
            Ok(Ok(())) => Outcome::Passed,
            Ok(Err(Fail::Failed(why))) => Outcome::Failed(why),
            Ok(Err(Fail::Skipped(why))) => Outcome::Skipped(why),
            Err(p) => Outcome::Failed(format!(
                "panicked: {}",
                p.downcast_ref::<String>()
                    .map(String::as_str)
                    .or_else(|| p.downcast_ref::<&str>().copied())
                    .unwrap_or("?")
            )),
        };
        self.checks.push(Check {
            area,
            name,
            outcome,
        });
    }
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for c in &self.checks {
            match &c.outcome {
                Outcome::Passed => writeln!(f, "ok      {}::{}", c.area, c.name)?,
                Outcome::Failed(why) => writeln!(f, "FAILED  {}::{}: {why}", c.area, c.name)?,
                Outcome::Skipped(why) => writeln!(f, "skipped {}::{}: {why}", c.area, c.name)?,
            }
        }
        let failed = self.failures().count();
        writeln!(f, "{} checks, {failed} failed", self.checks.len())
    }
}

enum Fail {
    Failed(String),
    Skipped(String),
}

impl<E: fmt::Display> From<E> for Fail {
    fn from(e: E) -> Fail {
        Fail::Failed(e.to_string())
    }
}

fn fail<T>(why: impl Into<String>) -> Result<T, Fail> {
    Err(Fail::Failed(why.into()))
}

fn ensure(ok: bool, why: impl FnOnce() -> String) -> Result<(), Fail> {
    if ok {
        Ok(())
    } else {
        fail(why())
    }
}

/// Runs every check on `host`. Files go in a new folder under `scratch`,
/// removed afterwards; HTTP is checked against a server on this machine's
/// loopback, started with the standard library.
pub fn all(host: &dyn Host, scratch: &Path) -> Report {
    let mut report = Report::default();
    files(&mut report, host.files(), scratch);
    network(&mut report, host.network());
    http(&mut report, host.http());
    platform(&mut report, host.platform());
    environment(&mut report, host.environment());
    report
}

/// Path `name` in `dir`, joined as an app's paths are (see
/// [`names::join`](super::names::join)).
fn at(dir: &Path, name: &str) -> PathBuf {
    super::names::join(dir, name)
}

/// The file system: reads, writes, listings, renames and the names iOS
/// allows that other systems may not.
pub fn files(report: &mut Report, fs: &dyn Files, scratch: &Path) {
    // A run counter as well as the time: the clock can give two runs in
    // one process (two tests at once) the same name.
    static RUNS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let run = RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = at(
        scratch,
        &format!(
            "cerise-host-checks-{}-{}-{run}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ),
    );
    let a = "files";
    report.run(a, "create_dir_all", || {
        Ok(fs.create_dir_all(&at(&dir, "sub"))?)
    });
    report.run(a, "write_then_read", || {
        fs.write(&at(&dir, "f.txt"), b"hello")?;
        let got = fs.read(&at(&dir, "f.txt"))?;
        ensure(got == b"hello", || format!("read back {got:?}"))
    });
    report.run(a, "stat", || {
        let st = fs.stat(&at(&dir, "f.txt"))?;
        ensure(st.kind == Kind::File && st.len == 5, || format!("{st:?}"))?;
        let st = fs.stat(&at(&dir, "sub"))?;
        ensure(st.kind == Kind::Directory, || format!("{st:?}"))
    });
    report.run(a, "missing_is_not_found", || {
        match fs.stat(&at(&dir, "missing")) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            other => fail(format!("{other:?}")),
        }
    });
    report.run(a, "read_dir", || {
        let mut names: Vec<_> = fs.read_dir(&dir)?.into_iter().map(|e| e.name).collect();
        names.sort();
        ensure(names == ["f.txt", "sub"], || format!("{names:?}"))
    });
    report.run(a, "create_new_refuses_existing", || {
        let o = OpenOptions {
            write: true,
            create_new: true,
            ..OpenOptions::default()
        };
        match fs.open(&at(&dir, "f.txt"), o) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(()),
            Err(e) => fail(format!("{e} ({:?})", e.kind())),
            Ok(_) => fail("opened"),
        }
    });
    report.run(a, "append_seek_truncate", || {
        // `open(path, O_RDWR | O_APPEND)`.
        let o = OpenOptions {
            read: true,
            write: true,
            append: true,
            ..OpenOptions::default()
        };
        let mut f = fs.open(&at(&dir, "f.txt"), o)?;
        f.write_all(b" world")?;
        f.set_len(8)?;
        let mut s = String::new();
        f.rewind()?;
        f.read_to_string(&mut s)?;
        ensure(s == "hello wo", || format!("{s:?}"))?;
        ensure(f.stat()?.len == 8, || "stat after set_len".into())
    });
    report.run(a, "rename_and_remove", || {
        fs.rename(&at(&dir, "f.txt"), &at(&dir, "g.txt"))?;
        ensure(fs.stat(&at(&dir, "f.txt")).is_err(), || {
            "old name remains".into()
        })?;
        fs.remove_file(&at(&dir, "g.txt"))?;
        ensure(fs.stat(&at(&dir, "g.txt")).is_err(), || {
            "still there".into()
        })
    });
    report.run(a, "names_ios_allows", || {
        for name in ["a:b", "what?", "NUL.txt", "con", "end.", "tab\there", "é😀"] {
            fs.write(&at(&dir, name), name.as_bytes())
                .map_err(|e| format!("{name:?}: {e}"))?;
            let got = fs.read(&at(&dir, name))?;
            ensure(got == name.as_bytes(), || {
                format!("{name:?} read back {got:?}")
            })?;
        }
        let names: Vec<_> = fs.read_dir(&dir)?.into_iter().map(|e| e.name).collect();
        for name in ["a:b", "what?", "NUL.txt", "con", "end.", "tab\there", "é😀"] {
            ensure(names.iter().any(|n| n == name), || {
                format!("{name:?} not in {names:?}")
            })?;
            fs.remove_file(&at(&dir, name))?;
        }
        Ok(())
    });
    report.run(a, "symlink", || {
        match fs.symlink(Path::new("sub"), &at(&dir, "link")) {
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::Unsupported | io::ErrorKind::PermissionDenied
                ) =>
            {
                return Err(Fail::Skipped(e.to_string()))
            }
            r => r?,
        }
        ensure(fs.lstat(&at(&dir, "link"))?.kind == Kind::Symlink, || {
            "lstat".into()
        })?;
        ensure(fs.stat(&at(&dir, "link"))?.kind == Kind::Directory, || {
            "stat".into()
        })?;
        let target = fs.read_link(&at(&dir, "link"))?;
        ensure(target == Path::new("sub"), || format!("{target:?}"))?;
        fs.remove_file(&at(&dir, "link"))
            .or_else(|_| fs.remove_dir(&at(&dir, "link")))?;
        Ok(())
    });
    report.run(a, "remove_dir_all", || {
        fs.remove_dir_all(&dir)?;
        ensure(fs.stat(&dir).is_err(), || "still there".into())
    });
}

fn loopback(
    net: &dyn Network,
    kind: SocketKind,
) -> Result<(Box<dyn super::net::Socket>, SocketAddr), Fail> {
    let s = net.socket(Family::V4, kind)?;
    s.bind(&"127.0.0.1:0".parse().unwrap())?;
    let addr = s
        .local_addr()?
        .ok_or_else(|| Fail::Failed("no local address".into()))?;
    Ok((s, addr))
}

/// Sockets and name lookup on this machine's loopback.
pub fn network(report: &mut Report, net: &dyn Network) {
    let a = "network";
    report.run(a, "tcp_round_trip", || {
        let (server, addr) = loopback(net, SocketKind::Stream)?;
        server.listen(1)?;
        let client = net.socket(Family::V4, SocketKind::Stream)?;
        client.connect(&addr)?;
        let (conn, _) = server.accept()?;
        client.send_to(b"ping", None)?;
        let mut buf = [0u8; 8];
        let (n, _) = conn.recv_from(&mut buf, true)?;
        ensure(n == 4, || format!("peeked {n}"))?;
        let (n, _) = conn.recv_from(&mut buf, false)?;
        ensure(&buf[..n] == b"ping", || format!("{:?}", &buf[..n]))?;
        ensure(client.peer_addr()? == Some(addr), || "peer address".into())
    });
    report.run(a, "udp_round_trip", || {
        let (a1, addr1) = loopback(net, SocketKind::Datagram)?;
        let (a2, addr2) = loopback(net, SocketKind::Datagram)?;
        a2.send_to(b"hi", Some(&addr1))?;
        a1.set_timeout(true, Some(Duration::from_secs(5)))?;
        let mut buf = [0u8; 8];
        let (n, from) = a1.recv_from(&mut buf, false)?;
        ensure(&buf[..n] == b"hi" && from == Some(addr2), || {
            format!("{n} from {from:?}")
        })
    });
    report.run(a, "nonblocking_accept_would_block", || {
        let (server, _) = loopback(net, SocketKind::Stream)?;
        server.listen(1)?;
        server.set_nonblocking(true)?;
        match server.accept() {
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(()),
            Err(e) => fail(format!("{e} ({:?})", e.kind())),
            Ok(_) => fail("accepted a connection nobody made"),
        }
    });
    report.run(a, "resolve_localhost", || {
        let addrs = net.resolve("localhost", 80)?;
        ensure(
            !addrs.is_empty() && addrs.iter().all(|a| a.ip().is_loopback() && a.port() == 80),
            || format!("{addrs:?}"),
        )
    });
}

/// Starts a one-request HTTP server on the loopback and returns its URL.
fn serve_once(reply: &'static [u8]) -> io::Result<String> {
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let url = format!("http://{}/check", listener.local_addr()?);
    std::thread::spawn(move || {
        if let Ok((mut s, _)) = listener.accept() {
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf);
            let _ = s.write_all(reply);
        }
    });
    Ok(url)
}

/// HTTP requests, against a server on the loopback.
pub fn http(report: &mut Report, http: &dyn Http) {
    report.run("http", "get", || {
        let url = serve_once(
            b"HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello",
        )?;
        let request = Request {
            method: "GET".into(),
            url,
            timeout: 10.0,
            ..Request::default()
        };
        let (mut head, mut body) = (None, Vec::new());
        http.run(&request, &Cancel::default(), &mut |e| match e {
            Event::Head(h) => head = Some(h),
            Event::Data(d) => body.extend(d),
            _ => {}
        })
        .map_err(|e| format!("{:?}: {}", e.kind, e.detail))?;
        let head = head.ok_or_else(|| Fail::Failed("no head".into()))?;
        ensure(head.status == 200, || format!("status {}", head.status))?;
        ensure(head.mime_type.as_deref() == Some("text/plain"), || {
            format!("{:?}", head.mime_type)
        })?;
        ensure(body == b"hello", || format!("{body:?}"))
    });
}

/// The clock and helper threads.
pub fn platform(report: &mut Report, platform: &dyn Platform) {
    report.run("platform", "now_is_plausible", || {
        let secs = platform.now().duration_since(UNIX_EPOCH)?.as_secs();
        // 2001-01-01 (Apple's reference date) to 2200.
        ensure((978_307_200..7_258_118_400).contains(&secs), || {
            format!("{secs} seconds since 1970")
        })
    });
    report.run("platform", "spawn_runs_work", || {
        let (tx, rx) = mpsc::channel();
        platform.spawn(
            "cerise host check",
            Box::new(move || {
                let _ = tx.send(std::thread::current().name().map(str::to_owned));
            }),
        )?;
        rx.recv_timeout(Duration::from_secs(10))
            .map(|_| ())
            .map_err(|_| Fail::Failed("work didn't run within 10 seconds".into()))
    });
}

/// Folders, settings, locale and time zone.
pub fn environment(report: &mut Report, env: &dyn Environment) {
    let a = "environment";
    report.run(a, "data_container", || {
        let p = env.data_container("com.example.check");
        ensure(!p.as_os_str().is_empty(), || "empty path".into())
    });
    report.run(a, "locale", || {
        let l = env.locale();
        let lang = l.split(['_', '-']).next().unwrap_or("");
        ensure(
            (2..=3).contains(&lang.len()) && lang.chars().all(|c| c.is_ascii_lowercase()),
            || format!("{l:?} doesn't start with a language code"),
        )
    });
    report.run(a, "preferred_languages", || {
        let langs = env.preferred_languages();
        ensure(
            !langs.is_empty() && langs.iter().all(|l| !l.is_empty()),
            || format!("{langs:?}"),
        )
    });
    report.run(a, "time_zone", || {
        let z = env.time_zone(1_700_000_000);
        ensure(
            z.seconds.abs() <= 14 * 3600 && !z.abbreviation.is_empty(),
            || format!("{z:?}"),
        )
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_standard_host_passes() {
        let report = all(&super::super::StdHost, &std::env::temp_dir());
        assert!(report.passed(), "{report}");
        assert!(report.checks.len() > 15);
    }

    #[test]
    fn failures_are_reported() {
        struct NoFiles;
        impl Files for NoFiles {
            fn write(&self, _: &Path, _: &[u8]) -> io::Result<()> {
                Err(io::ErrorKind::Other.into())
            }
        }
        let mut report = Report::default();
        files(&mut report, &NoFiles, &std::env::temp_dir());
        assert!(!report.passed());
        assert!(report.failures().any(|c| c.name == "write_then_read"));
        assert!(report
            .to_string()
            .contains("FAILED  files::write_then_read"));
    }
}
