// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! Run the bundled `zorvia api-serve` and track its readiness.

use crate::{paths, secrets};
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use tauri::Manager;

const READY_TIMEOUT: Duration = Duration::from_secs(40);
const POLL_INTERVAL: Duration = Duration::from_millis(200);

/// The log is capped per launch so a chatty server cannot fill the disk.
const LOG_LIMIT: usize = 10 * 1024 * 1024;

pub enum ServerStatus {
    Ready { url: String },
    Failed(String),
}

#[derive(Default)]
struct Process {
    child: Option<Child>,
    /// Set on quit, so a server spawned afterwards is killed at once.
    stopping: bool,
}

#[derive(Default)]
pub struct ServerState {
    status: Mutex<Option<ServerStatus>>,
    process: Mutex<Process>,
}

impl ServerState {
    fn set_status(&self, status: ServerStatus) {
        if let Ok(mut g) = self.status.lock() {
            *g = Some(status);
        }
    }

    /// Takes ownership of the child immediately, so quitting while it is still
    /// starting does not leave it running.
    fn adopt(&self, mut child: Child) -> bool {
        match self.process.lock() {
            Ok(mut p) if !p.stopping => {
                p.child = Some(child);
                true
            }
            _ => {
                kill(&mut child);
                false
            }
        }
    }

    /// The exit status, once the adopted child has ended by itself.
    fn exited(&self) -> Option<ExitStatus> {
        let mut p = self.process.lock().ok()?;
        p.child.as_mut()?.try_wait().ok().flatten()
    }

    fn stopping(&self) -> bool {
        self.process.lock().map_or(true, |p| p.stopping)
    }

    fn kill_child(&self) {
        if let Ok(mut p) = self.process.lock() {
            if let Some(mut c) = p.child.take() {
                kill(&mut c);
            }
        }
    }
}

fn kill(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

/// The previous port if it is still free. The web console keeps its sign-in,
/// theme and favorites per origin, so a new port each launch loses them all.
fn pick_port(remembered: &Path) -> Result<u16, String> {
    let previous = fs::read_to_string(remembered)
        .ok()
        .and_then(|s| s.trim().parse::<u16>().ok())
        .filter(|p| *p >= 1024);
    let listener = previous
        .and_then(|p| TcpListener::bind(("127.0.0.1", p)).ok())
        .map_or_else(|| TcpListener::bind(("127.0.0.1", 0)), Ok)
        .map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let _ = fs::write(remembered, port.to_string());
    Ok(port)
}

pub fn log_path() -> PathBuf {
    paths::app_data_dir().join("server.log")
}

/// Starts a new owner-only log, keeping the previous one as `server.log.1`.
fn open_log(path: &Path) -> Option<Arc<Mutex<(File, usize)>>> {
    let _ = fs::rename(path, path.with_extension("log.1"));
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .mode(0o600)
        .open(path)
        .ok()?;
    Some(Arc::new(Mutex::new((file, 0))))
}

fn forward(stream: impl Read + Send + 'static, log: Option<Arc<Mutex<(File, usize)>>>) {
    thread::spawn(move || {
        for line in BufReader::new(stream).split(b'\n').map_while(Result::ok) {
            let line = String::from_utf8_lossy(&line);
            eprintln!("[zorvia] {line}");
            if let Some(Ok(mut g)) = log.as_ref().map(|l| l.lock()) {
                if g.1 < LOG_LIMIT {
                    g.1 += line.len() + 1;
                    let _ = writeln!(g.0, "{line}");
                }
            }
        }
    });
}

/// True once `GET /api/health` answers 200 (the TCP port opening first is
/// not enough: the server binds before its Kubernetes client is ready).
fn healthy(port: u16) -> bool {
    let Ok(mut s) =
        TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), Duration::from_millis(500))
    else {
        return false;
    };
    let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
    if s.write_all(b"GET /api/health HTTP/1.0\r\nHost: 127.0.0.1\r\n\r\n")
        .is_err()
    {
        return false;
    }
    let mut buf = [0u8; 32];
    let n = s.read(&mut buf).unwrap_or(0);
    std::str::from_utf8(&buf[..n]).is_ok_and(|h| h.contains(" 200"))
}

fn spawn_serve(
    resource_dir: Option<PathBuf>,
    settings: &paths::AppSettings,
) -> Result<(Child, u16), String> {
    let bin = paths::resolve_zorvia_bin(resource_dir.clone())?;
    let web = paths::resolve_web_dir(resource_dir);
    let data = paths::app_data_dir();
    paths::ensure_private_dir(&data)?;
    let port = pick_port(&data.join("port"))?;

    let mut cmd = Command::new(&bin);
    cmd.args([
        "api",
        "api-serve",
        "--host",
        "127.0.0.1",
        "--port",
        &port.to_string(),
    ])
    .current_dir(&data)
    .env("ZORVIA_WEB_DIR", &web)
    .env("ZORVIA_ALLOW_NO_CLUSTER", "1")
    .env("ZORVIA_JWT_SECRET", secrets::jwt_secret()?)
    .env("ZORVIA_ADMIN_USER", "admin")
    .env("ZORVIA_ADMIN_PASSWORD", secrets::admin_password()?)
    .env("ZORVIA_AUTH_DB", data.join("auth.db"))
    .env("ZORVIA_AUDIT_DB", data.join("audit.db"))
    .env("ZORVIA_OPS_DB", data.join("ops.db"))
    .stdin(Stdio::null())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());
    if let Some(p) = paths::login_shell_path() {
        cmd.env("PATH", p);
    }
    if let Some(k) = settings
        .kubeconfig
        .as_deref()
        .filter(|s| !s.trim().is_empty())
    {
        cmd.env(
            "KUBECONFIG",
            paths::expand_tilde(k.trim(), dirs::home_dir().as_deref()),
        );
    }
    if let Some(n) = settings
        .namespace
        .as_deref()
        .filter(|s| !s.trim().is_empty())
    {
        cmd.env("ZORVIA_NAMESPACE", n.trim());
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("failed to launch {} ({e})", bin.display()))?;
    let log = open_log(&log_path());
    if let Some(o) = child.stdout.take() {
        forward(o, log.clone());
    }
    if let Some(e) = child.stderr.take() {
        forward(e, log);
    }
    Ok((child, port))
}

pub fn start_in_background(app: tauri::AppHandle) {
    thread::spawn(move || {
        let state = app.state::<ServerState>();
        let settings = match paths::load_settings() {
            Ok(s) => s,
            Err(e) => return state.set_status(ServerStatus::Failed(e)),
        };
        if let Some(url) = settings
            .remote_url
            .as_deref()
            .filter(|u| !u.trim().is_empty())
        {
            return state.set_status(match paths::normalize_remote_url(url) {
                Ok(url) => ServerStatus::Ready { url },
                Err(e) => ServerStatus::Failed(e),
            });
        }
        let (child, port) = match spawn_serve(app.path().resource_dir().ok(), &settings) {
            Ok(v) => v,
            Err(e) => return state.set_status(ServerStatus::Failed(e)),
        };
        if !state.adopt(child) {
            return;
        }
        let start = Instant::now();
        loop {
            if let Some(status) = state.exited() {
                return state.set_status(ServerStatus::Failed(format!(
                    "zorvia exited early ({status}). Choose View > Show Server Log for the reason."
                )));
            }
            if healthy(port) {
                break;
            }
            if state.stopping() {
                return;
            }
            if start.elapsed() >= READY_TIMEOUT {
                state.kill_child();
                return state.set_status(ServerStatus::Failed(format!(
                    "zorvia did not become healthy on port {port} within {}s",
                    READY_TIMEOUT.as_secs()
                )));
            }
            thread::sleep(POLL_INTERVAL);
        }
        state.set_status(ServerStatus::Ready {
            url: format!("http://127.0.0.1:{port}/"),
        });
        while !state.stopping() {
            if let Some(status) = state.exited() {
                state.set_status(ServerStatus::Failed(format!("zorvia stopped ({status})")));
                crate::notify(
                    &app,
                    "The server stopped. Choose View > Show Server Log, then reopen Zorvia.".into(),
                );
                return;
            }
            thread::sleep(Duration::from_secs(2));
        }
    });
}

/// `Ok(None)` = starting, `Ok(Some(url))` = ready, `Err` = failed.
pub fn app_url(state: &ServerState) -> Result<Option<String>, String> {
    match state
        .status
        .lock()
        .map_err(|_| "server state poisoned")?
        .as_ref()
    {
        None => Ok(None),
        Some(ServerStatus::Ready { url }) => Ok(Some(url.clone())),
        Some(ServerStatus::Failed(e)) => Err(e.clone()),
    }
}

pub fn shutdown(state: &ServerState) {
    if let Ok(mut p) = state.process.lock() {
        p.stopping = true;
    }
    state.kill_child();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sleeper() -> Child {
        Command::new("/bin/sleep").arg("30").spawn().unwrap()
    }

    fn alive(pid: u32) -> bool {
        Command::new("/bin/kill")
            .args(["-0", &pid.to_string()])
            .stderr(Stdio::null())
            .status()
            .unwrap()
            .success()
    }

    #[test]
    fn quitting_during_startup_stops_the_server() {
        let state = ServerState::default();
        let child = sleeper();
        let pid = child.id();
        assert!(state.adopt(child));
        shutdown(&state);
        assert!(!alive(pid));

        let late = sleeper();
        let pid = late.id();
        assert!(!state.adopt(late));
        assert!(!alive(pid));
    }

    #[test]
    fn the_port_is_reused_unless_taken() {
        let file = crate::testutil::temp_dir("port").join("port");
        // Processes that other tests spawn can hold a just-closed socket for a
        // moment (macOS sets close-on-exec after creating it), so allow retries.
        let mut first = pick_port(&file).unwrap();
        let reused = (0..10).any(|_| {
            let next = pick_port(&file).unwrap();
            std::mem::replace(&mut first, next) == next
        });
        assert!(reused);
        let _held = (0..100)
            .find_map(|_| {
                TcpListener::bind(("127.0.0.1", first))
                    .map_err(|_| thread::sleep(Duration::from_millis(50)))
                    .ok()
            })
            .expect("port stays busy");
        assert_ne!(pick_port(&file).unwrap(), first);
    }

    #[test]
    fn the_log_is_private_and_the_previous_one_kept() {
        use std::os::unix::fs::PermissionsExt;
        let path = crate::testutil::temp_dir("log").join("server.log");
        fs::write(&path, "old").unwrap();
        open_log(&path).unwrap();
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(
            fs::read_to_string(path.with_extension("log.1")).unwrap(),
            "old"
        );
    }
}
