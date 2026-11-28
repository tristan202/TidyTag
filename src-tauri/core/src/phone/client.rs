//! Talks to TidyTag Companion on an Android phone: HTTP over the local network with a pairing
//! token, UDP broadcast to find phones, and the paired phones in the settings ([Phones]).
// from: phoneclient.pas

use base64::Engine;
use serde_json::{json, Value};
use std::net::UdpSocket;
use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, AtomicU16, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const SVARER_IKKE: &str = "Telefonen svarer ikke (%s). Er TidyTag Companion tændt, og er telefonen på samme Wi-Fi?";
const TELEFON_FEJL: &str = "Telefonen svarede: %s";
const IKKE_PARRET: &str = "Telefonen kender ikke denne pc længere. Par den igen under \"Tilføj telefon\".";
const SECTION: &str = "Phones";
/// after a failure, fail at once instead of waiting 15 s for every file
const DOWN_FOR: Duration = Duration::from_secs(30);
const TIMEOUT: Duration = Duration::from_secs(15);

static DISCOVERY_PORT: AtomicU16 = AtomicU16::new(47101);
static SETTINGS_FILE: Mutex<Option<PathBuf>> = Mutex::new(None);

/// The tests use their own ports and ini.
pub fn set_discovery_port(port: u16) {
    DISCOVERY_PORT.store(port, Ordering::SeqCst);
}
pub fn set_phone_settings_file(path: Option<PathBuf>) {
    *SETTINGS_FILE.lock().unwrap_or_else(|e| e.into_inner()) = path;
}
fn settings_file() -> PathBuf {
    SETTINGS_FILE.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_else(crate::settings::settings_path)
}

#[derive(Debug, Clone, PartialEq)]
pub struct PhoneEntry {
    pub name: String,
    pub is_dir: bool,
    pub size: i64,
    /// ms since 1970
    pub mtime: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PhoneInfo {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone)]
pub struct PhonePeek {
    pub path: String,
    pub size: i64,
    pub mtime: i64,
    pub head: Vec<u8>,
    pub tail: Vec<u8>,
}

// from: UrlEncode (UTF-8 bytes; '/' stays)
fn url_encode(s: &str) -> String {
    s.bytes()
        .map(|b| if b.is_ascii_alphanumeric() || b"-_.~/".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect()
}

fn entry_from(v: &Value) -> PhoneEntry {
    PhoneEntry {
        name: v["name"].as_str().unwrap_or("").into(),
        is_dir: v["dir"].as_bool().unwrap_or(false),
        size: v["size"].as_i64().unwrap_or(0),
        mtime: v["mtime"].as_i64().unwrap_or(0),
    }
}

fn parse(b: &[u8]) -> Result<Value, String> {
    serde_json::from_slice(b).map_err(|e| format!("{TELEFON_FEJL}|{e}"))
}

struct Inner {
    info: PhoneInfo,
    client: reqwest::blocking::Client,
    down_until: Option<Instant>,
    last_probe: Instant,
}

/// One phone. Requests are serialised (1.2's global lock), so it can be shared by threads.
// from: TPhone
pub struct Phone {
    inner: Mutex<Inner>,
    token: String,
    sent: AtomicI64,
}

/// 15 s plus 1 s per 64 KB moved: reqwest's blocking timeout is a deadline for the whole
/// request, where 1.2's WinInet timeouts were per operation (a big peek on slow Wi-Fi).
fn timeout_for(bytes: usize) -> Duration {
    TIMEOUT + Duration::from_secs((bytes / 65536) as u64)
}

/// The bytes a request moves besides its body: a read's length, a peek's heads and tails
/// (base64, so 4/3).
fn expected_bytes(path: &str, query: &[(&str, String)], body: &[u8]) -> usize {
    match path {
        "/v1/read" => query.iter().find(|(k, _)| *k == "len").and_then(|(_, v)| v.parse().ok()).unwrap_or(0),
        "/v1/peek" => serde_json::from_slice::<Value>(body)
            .map(|j| {
                let n = j["paths"].as_array().map_or(0, |a| a.len());
                n * (j["head"].as_u64().unwrap_or(0) + j["tail"].as_u64().unwrap_or(0)) as usize * 4 / 3
            })
            .unwrap_or(0),
        _ => 0,
    }
}

fn http_client() -> reqwest::blocking::Client {
    // direct: a proxy must never see local traffic
    reqwest::blocking::Client::builder().no_proxy().connect_timeout(TIMEOUT).timeout(TIMEOUT).build().expect("http client")
}

impl Phone {
    pub fn new(info: PhoneInfo, token: &str) -> Phone {
        Phone {
            inner: Mutex::new(Inner { info, client: http_client(), down_until: None, last_probe: Instant::now() }),
            token: token.into(),
            sent: AtomicI64::new(0),
        }
    }

    pub fn info(&self) -> PhoneInfo {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).info.clone()
    }

    /// Bytes sent in request bodies (the tests check that rewrites do not upload audio).
    pub fn bytes_sent(&self) -> i64 {
        self.sent.load(Ordering::SeqCst)
    }

    // from: TPhone.Send
    fn send(&self, inner: &Inner, method: &str, path: &str, query: &[(&str, String)], body: &[u8]) -> Result<(u16, Vec<u8>), String> {
        let mut url = format!("http://{}:{}{path}", inner.info.host, inner.info.port);
        for (i, (k, v)) in query.iter().enumerate() {
            url += &format!("{}{k}={}", if i == 0 { '?' } else { '&' }, url_encode(v));
        }
        let method = reqwest::Method::from_bytes(method.as_bytes()).map_err(|e| e.to_string())?;
        let mut req = inner.client.request(method, url).timeout(timeout_for(body.len() + expected_bytes(path, query, body)));
        req = if self.token.is_empty() { req.header("Content-Type", "application/json") } else { req.header("X-TidyTag-Token", &self.token) };
        if !body.is_empty() {
            req = req.body(body.to_vec());
        }
        let down = |e: reqwest::Error| format!("{SVARER_IKKE}|{}", if e.is_timeout() { "timeout" } else if e.is_connect() { "connect" } else { "http" });
        let resp = req.send().map_err(down)?;
        self.sent.fetch_add(body.len() as i64, Ordering::SeqCst);
        let status = resp.status().as_u16();
        Ok((status, resp.bytes().map_err(down)?.to_vec()))
    }

    /// While a phone is down, a short broadcast every 2 s tells whether its app is back.
    // from: TPhone.BackAgain
    fn back_again(&self, inner: &mut Inner) -> bool {
        if inner.last_probe.elapsed() < Duration::from_secs(2) {
            return false;
        }
        inner.last_probe = Instant::now();
        let Some(f) = discover(300, 0).into_iter().find(|f| f.id == inner.info.id) else { return false };
        self.moved(inner, f);
        inner.down_until = None;
        true
    }

    fn moved(&self, inner: &mut Inner, found: PhoneInfo) {
        if found.host != inner.info.host || found.port != inner.info.port {
            inner.info = found;
            if !self.token.is_empty() {
                save_paired(&inner.info, &self.token);
            }
        }
    }

    // from: TPhone.Request
    fn request(&self, method: &str, path: &str, query: &[(&str, String)], body: &[u8]) -> Result<(u16, Vec<u8>), String> {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if inner.down_until.is_some_and(|t| Instant::now() < t) && !self.back_again(&mut inner) {
            return Err(format!("{SVARER_IKKE}|-"));
        }
        match self.send(&inner, method, path, query, body) {
            Ok(r) => Ok(r),
            Err(e) => {
                // the app may be back on another address (DHCP, restarted): retry there once.
                // The old address never got the request, so even a rename is safe to repeat.
                let (id, host, port) = (inner.info.id.clone(), inner.info.host.clone(), inner.info.port);
                if let Some(f) = discover(1500, 0).into_iter().find(|f| f.id == id && (f.host != host || f.port != port)) {
                    self.moved(&mut inner, f);
                    if let Ok(r) = self.send(&inner, method, path, query, body) {
                        return Ok(r);
                    }
                }
                inner.down_until = Some(Instant::now() + DOWN_FOR);
                inner.last_probe = Instant::now();
                Err(e)
            }
        }
    }

    // from: TPhone.Call
    fn call(&self, method: &str, path: &str, query: &[(&str, String)], body: &[u8]) -> Result<Vec<u8>, String> {
        let (status, b) = self.request(method, path, query, body)?;
        match status {
            200 => Ok(b),
            401 => Err(IKKE_PARRET.into()),
            _ => {
                let msg = serde_json::from_slice::<Value>(&b).ok().and_then(|j| j["error"].as_str().map(str::to_string)).unwrap_or(status.to_string());
                Err(format!("{TELEFON_FEJL}|{msg}"))
            }
        }
    }

    pub fn list(&self, rel: &str) -> Result<Vec<PhoneEntry>, String> {
        let j = parse(&self.call("GET", "/v1/list", &[("path", rel.into())], &[])?)?;
        Ok(j.as_array().map(|a| a.iter().map(entry_from).collect()).unwrap_or_default())
    }

    pub fn read(&self, rel: &str, offset: i64, len: usize) -> Result<Vec<u8>, String> {
        self.call("GET", "/v1/read", &[("path", rel.into()), ("offset", offset.to_string()), ("len", len.to_string())], &[])
    }

    pub fn peek(&self, rels: &[String], head: usize, tail: usize) -> Result<Vec<PhonePeek>, String> {
        let body = json!({ "paths": rels, "head": head, "tail": tail }).to_string();
        let j = parse(&self.call("POST", "/v1/peek", &[], body.as_bytes())?)?;
        let b64 = |v: &Value| base64::engine::general_purpose::STANDARD.decode(v.as_str().unwrap_or("")).unwrap_or_default();
        Ok(j.as_array()
            .map(|a| {
                a.iter()
                    .map(|o| PhonePeek {
                        path: o["path"].as_str().unwrap_or("").into(),
                        size: o["size"].as_i64().unwrap_or(0),
                        mtime: o["mtime"].as_i64().unwrap_or(0),
                        head: b64(&o["head"]),
                        tail: b64(&o["tail"]),
                    })
                    .collect()
            })
            .unwrap_or_default())
    }

    pub fn write(&self, rel: &str, offset: i64, data: &[u8]) -> Result<(), String> {
        self.call("POST", "/v1/write", &[("path", rel.into()), ("offset", offset.to_string())], data).map(drop)
    }
    pub fn truncate(&self, rel: &str, len: i64) -> Result<(), String> {
        self.call("POST", "/v1/truncate", &[("path", rel.into()), ("len", len.to_string())], &[]).map(drop)
    }
    pub fn create_file(&self, rel: &str) -> Result<(), String> {
        self.call("POST", "/v1/create", &[("path", rel.into())], &[]).map(drop)
    }
    pub fn rename(&self, from: &str, to: &str, replace: bool) -> Result<(), String> {
        self.call("POST", "/v1/rename", &[("from", from.into()), ("to", to.into()), ("replace", if replace { "1" } else { "0" }.into())], &[]).map(drop)
    }
    pub fn mkdir(&self, rel: &str) -> Result<(), String> {
        self.call("POST", "/v1/mkdir", &[("path", rel.into())], &[]).map(drop)
    }
    /// Empty folders only.
    pub fn rmdir(&self, rel: &str) -> Result<(), String> {
        self.call("POST", "/v1/rmdir", &[("path", rel.into())], &[]).map(drop)
    }

    /// None when it does not exist.
    pub fn stat(&self, rel: &str) -> Result<Option<PhoneEntry>, String> {
        let (status, b) = self.request("GET", "/v1/stat", &[("path", rel.into())], &[])?;
        if status == 404 {
            return Ok(None);
        }
        let b = if status == 200 { b } else { self.call("GET", "/v1/stat", &[("path", rel.into())], &[])? };
        Ok(Some(entry_from(&parse(&b)?)))
    }

    pub fn copy_range(&self, src: &str, src_offset: i64, len: i64, dst: &str, dst_offset: i64) -> Result<(), String> {
        let q = [("src", src.into()), ("srcOffset", src_offset.to_string()), ("len", len.to_string()), ("dst", dst.into()), ("dstOffset", dst_offset.to_string())];
        self.call("POST", "/v1/copy", &q, &[]).map(drop)
    }

    /// The files it refused (non-media files on a real phone).
    pub fn trash(&self, rels: &[String]) -> Result<Vec<String>, String> {
        let j = parse(&self.call("POST", "/v1/trash", &[], json!({ "paths": rels }).to_string().as_bytes())?)?;
        Ok(j["refused"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default())
    }

    pub fn set_mtime(&self, rel: &str, ms: i64) -> Result<(), String> {
        self.call("POST", "/v1/mtime", &[("path", rel.into()), ("ms", ms.to_string())], &[]).map(drop)
    }
}

/// Broadcasts TIDYTAG? (and asks the loopback address, for the desktop test server).
/// `port` 0 = the discovery port (47101).
// from: DiscoverPhones
pub fn discover(timeout_ms: u64, port: u16) -> Vec<PhoneInfo> {
    let port = if port == 0 { DISCOVERY_PORT.load(Ordering::SeqCst) } else { port };
    let mut out: Vec<PhoneInfo> = Vec::new();
    let Ok(s) = UdpSocket::bind("0.0.0.0:0") else { return out };
    let _ = s.set_broadcast(true);
    let _ = s.set_read_timeout(Some(Duration::from_millis(200)));
    let _ = s.send_to(b"TIDYTAG?", ("255.255.255.255", port));
    let _ = s.send_to(b"TIDYTAG?", ("127.0.0.1", port));
    let t = Instant::now();
    let mut buf = [0u8; 1024];
    while t.elapsed() < Duration::from_millis(timeout_ms) {
        let Ok((n, from)) = s.recv_from(&mut buf) else { continue };
        let Ok(j) = serde_json::from_slice::<Value>(&buf[..n]) else { continue }; // not ours
        let (Some(name), Some(p), Some(id)) = (j["name"].as_str(), j["port"].as_u64(), j["id"].as_str()) else { continue };
        if !out.iter().any(|i| i.id == id) {
            out.push(PhoneInfo { id: id.into(), name: name.into(), host: from.ip().to_string(), port: p as u16 });
        }
    }
    out
}

/// The token, or None for a wrong code (or a closed pairing).
// from: PairPhone
pub fn pair(info: &PhoneInfo, code: &str) -> Option<String> {
    let p = Phone::new(info.clone(), "");
    let pc = std::env::var("COMPUTERNAME").unwrap_or_default();
    let (status, b) = p.request("POST", "/v1/pair", &[], json!({ "code": code, "pcName": pc }).to_string().as_bytes()).ok()?;
    if status != 200 {
        return None;
    }
    serde_json::from_slice::<Value>(&b).ok()?["token"].as_str().map(str::to_string)
}

/// [Phones] <id>=<name>|<host>|<port>|<token>
// from: SavePairedPhone
pub fn save_paired(info: &PhoneInfo, token: &str) {
    if let Ok(mut ini) = crate::settings::Ini::load(&settings_file()) {
        ini.set(SECTION, &info.id, &format!("{}|{}|{}|{token}", info.name, info.host, info.port));
        let _ = ini.save();
    }
}

// from: ReadPaired
fn read_paired() -> Vec<(PhoneInfo, String)> {
    let Ok(ini) = crate::settings::Ini::load(&settings_file()) else { return Vec::new() };
    ini.section(SECTION)
        .into_iter()
        .filter_map(|(id, v)| {
            let p: Vec<&str> = v.split('|').collect();
            (p.len() >= 4).then(|| (PhoneInfo { id, name: p[0].into(), host: p[1].into(), port: p[2].parse().unwrap_or(0) }, p[3].to_string()))
        })
        .collect()
}

pub fn paired_names() -> Vec<String> {
    read_paired().into_iter().map(|(i, _)| i.name).collect()
}

// from: ForgetPhone
pub fn forget(name: &str) {
    let path = settings_file();
    let Ok(mut ini) = crate::settings::Ini::load(&path) else { return };
    let keep: Vec<(String, String)> = ini.section(SECTION).into_iter().filter(|(_, v)| !v.split('|').next().unwrap_or("").eq_ignore_ascii_case(name)).collect();
    ini.erase_section(SECTION);
    for (k, v) in keep {
        ini.set(SECTION, &k, &v);
    }
    let _ = ini.save();
}

/// A paired phone from the settings, found again by broadcast if its address changed; None if
/// it is not paired or cannot be reached.
// from: PhoneByName
pub fn phone_by_name(name: &str) -> Option<Phone> {
    let (info, token) = read_paired().into_iter().find(|(i, _)| i.name.eq_ignore_ascii_case(name))?;
    let p = Phone::new(info.clone(), &token);
    if p.stat("").is_ok() {
        return Some(p);
    }
    for f in discover(1500, 0).into_iter().filter(|f| f.id == info.id) {
        save_paired(&f, &token);
        let p = Phone::new(f, &token);
        if p.stat("").is_ok() {
            return Some(p);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phone::testserver::{scratch, write_pattern, Server, DISCOVERY, PORT, PORT2};

    fn setup(name: &str) -> Option<(Server, PhoneInfo, std::path::PathBuf)> {
        let work = scratch(name);
        write_pattern(&work.join("root").join("Music").join("a.mp3"), 5000);
        set_phone_settings_file(Some(work.join("phones.ini"))); // never the user's tidytag.ini
        let server = Server::start(&work.join("root"))?;
        let info = discover(1500, DISCOVERY).into_iter().next().expect("no phone found");
        Some((server, info, work))
    }

    /// reqwest's blocking timeout is a total deadline; 1.2's WinInet ones were per operation, so
    /// a big read or peek on slow Wi-Fi gets time for its bytes
    #[test]
    fn timeout_grows_with_the_bytes() {
        assert_eq!(timeout_for(0), Duration::from_secs(15));
        assert_eq!(timeout_for(65536), Duration::from_secs(16));
        assert!(timeout_for(50 * (65536 + 8192) * 4 / 3) >= Duration::from_secs(15 + 70), "a 50-file peek");
    }

    #[test]
    fn discovery_pairing_and_token() {
        let Some((_s, info, _w)) = setup("pair") else { return };
        assert_eq!(info.name, "Testtelefon");
        assert_eq!(info.port, PORT, "port from the answer");
        let tok = pair(&info, "123456").expect("right code gives a token");
        assert!(!tok.is_empty());
        assert!(pair(&info, "000000").is_none(), "wrong code refused");
        assert!(pair(&info, "123456").is_none(), "pairing closed after a pairing");
        assert!(!Phone::new(info.clone(), &tok).list("").unwrap().is_empty(), "token works");
    }

    #[test]
    fn list_read_write_create_rename_copy_stat_trash() {
        let Some((_s, info, _w)) = setup("lrw") else { return };
        let p = Phone::new(info, "tok");
        assert!(p.list("Music").unwrap().iter().any(|e| e.name == "a.mp3" && !e.is_dir && e.size == 5000), "Music/a.mp3 listed with its size");
        let b = p.read("Music/a.mp3", 4990, 100).unwrap();
        assert!(b.len() == 10 && b[0] == (4990 % 251) as u8, "read across the end");
        p.write("Music/a.mp3", 10, &[1, 2, 3]).unwrap();
        let b = p.read("Music/a.mp3", 9, 5).unwrap();
        assert!(b[0] == (9 % 251) as u8 && b[1] == 1 && b[3] == 3, "write applied");
        p.create_file("Music/b.mp3.tidytag-tmp").unwrap();
        p.write("Music/b.mp3.tidytag-tmp", 0, &[9]).unwrap();
        p.rename("Music/b.mp3.tidytag-tmp", "Music/Ny/b.mp3", false).unwrap();
        assert_eq!(p.stat("Music/Ny/b.mp3").unwrap().map(|e| e.size), Some(1), "create, rename into a new folder");
        p.copy_range("Music/a.mp3", 0, 100, "Music/Ny/b.mp3", 1).unwrap();
        assert_eq!(p.stat("Music/Ny/b.mp3").unwrap().map(|e| e.size), Some(101), "copy on the phone");
        assert!(p.stat("Music/findes-ikke.mp3").unwrap().is_none(), "stat of a missing file");
        assert_eq!(p.trash(&["Music/Ny/b.mp3".into()]).unwrap().len(), 1, "trash refused by the desktop storage");
        assert!(p.bytes_sent() >= 4);
    }

    #[test]
    fn peek_300_files() {
        let Some((_s, info, w)) = setup("peek") else { return };
        let names: Vec<String> = (0..300).map(|i| format!("Mange/{i:03}.mp3")).collect();
        for i in 0..300 {
            write_pattern(&w.join("root").join("Mange").join(format!("{i:03}.mp3")), 3000);
        }
        let r = Phone::new(info, "tok").peek(&names, 1024, 512).unwrap();
        assert_eq!(r.len(), 300, "300 files in one request");
        assert!(r[7].head.len() == 1024 && r[7].tail.len() == 512 && r[7].size == 3000, "head and tail sizes");
        assert_eq!(r[7].tail[0], ((3000 - 512) % 251) as u8, "tail from the end");
    }

    #[test]
    fn wrong_token_errors_with_ikke_parret() {
        let Some((_s, info, _w)) = setup("tok") else { return };
        let e = Phone::new(info, "wrong").list("").unwrap_err();
        assert!(e.starts_with("Telefonen kender ikke denne pc"), "wrong token: {e}");
    }

    #[test]
    fn follows_phone_to_new_port() {
        let Some((mut s, info, _w)) = setup("move") else { return };
        save_paired(&info, "tok");
        let open = Phone::new(info, "tok");
        s.restart_on(PORT2);
        assert!(!open.list("Music").unwrap().is_empty(), "an open connection follows the phone to its new port");
        let p = phone_by_name("Testtelefon").expect("paired phone by name");
        assert!(!p.list("Music").unwrap().is_empty(), "works on the new port without pairing again");
        assert_eq!(phone_by_name("Testtelefon").map(|p| p.info().port), Some(PORT2), "new port saved");
        assert_eq!(paired_names(), vec!["Testtelefon".to_string()]);
        forget("testtelefon");
        assert!(paired_names().is_empty());
    }

    #[test]
    fn down_then_back() {
        let Some((mut s, info, _w)) = setup("down") else { return };
        let p = Phone::new(info, "tok");
        s.stop();
        assert!(p.list("").is_err(), "the first call fails");
        let t = std::time::Instant::now();
        assert!(p.list("").is_err() && t.elapsed().as_millis() < 300, "the next call fails at once ({} ms)", t.elapsed().as_millis());
        s.restart_on(PORT2);
        std::thread::sleep(std::time::Duration::from_millis(2100));
        assert!(!p.list("Music").unwrap().is_empty(), "works again once the app is back");
    }
}
