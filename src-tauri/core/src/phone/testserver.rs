//! The Companion's desktop jar as a phone for the tests (TIDYTAG_COMPANION_JAR, TIDYTAG_JAVA).
//! One server at a time: the ports are fixed, so a server holds a process-wide lock.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

pub const PORT: u16 = 47240;
pub const DISCOVERY: u16 = 47241;
pub const PORT2: u16 = 47242;

static LOCK: Mutex<()> = Mutex::new(());

/// For tests that change the phone settings file without a server.
pub fn lock() -> MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

pub struct Server {
    child: Option<Child>,
    root: PathBuf,
    jar: String,
    java: String,
    _lock: MutexGuard<'static, ()>,
}

/// Writes a file of `size` bytes where byte i is i mod 251 (phoneclienttest's WriteFile).
pub fn write_pattern(path: &Path, size: usize) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, (0..size).map(|i| (i % 251) as u8).collect::<Vec<u8>>()).unwrap();
}

/// A fresh scratch folder under %TEMP% for one test.
pub fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("tidytag-phone-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

impl Server {
    /// None (the test is skipped) when the jar or java is not given.
    pub fn start(root: &Path) -> Option<Server> {
        let (Ok(jar), Ok(java)) = (std::env::var("TIDYTAG_COMPANION_JAR"), std::env::var("TIDYTAG_JAVA")) else {
            eprintln!("TIDYTAG_COMPANION_JAR / TIDYTAG_JAVA not set: phone test skipped");
            return None;
        };
        let lock = lock();
        super::client::set_discovery_port(DISCOVERY);
        let mut s = Server { child: None, root: root.to_path_buf(), jar, java, _lock: lock };
        s.restart_on(PORT);
        Some(s)
    }

    pub fn restart_on(&mut self, port: u16) {
        self.stop();
        let child = Command::new(&self.java)
            .args(["-jar", &self.jar, "--root"])
            .arg(&self.root)
            .args(["--port", &port.to_string(), "--token", "tok", "--code", "123456", "--discovery", &DISCOVERY.to_string(),
                "--name", "Testtelefon", "--id", "dev-1"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("start the desktop jar");
        self.child = Some(child);
        let t = Instant::now();
        while super::client::discover(300, DISCOVERY).iter().all(|p| p.port != port) && t.elapsed() < Duration::from_secs(15) {}
    }

    pub fn stop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop();
    }
}
