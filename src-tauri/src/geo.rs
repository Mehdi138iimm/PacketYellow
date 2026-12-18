//! Country of a VPN server, resolved from real data instead of its name.
//!
//! A config called "🇩🇪 Germany-Fast" may well be in Finland. So:
//!   1. if the caller already has trustworthy metadata it never asks us
//!   2. we resolve the host to an IP (IPv4 first, same as the dialer does)
//!   3. we look that IP up with a public geo service over HTTPS
//!   4. we cache the answer on disk so one host is asked once, not once per render
//!
//! Privacy: only the *server* address of a config is sent, never anything the
//! user browses. The whole feature is behind the "country lookup" switch in the
//! UI, and the only endpoint used is ipwho.is (HTTPS, no key, no account).
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::{OnceLock, RwLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

const TTL_SECS: u64 = 7 * 24 * 3600;
const MAX_HOSTS: usize = 60;
const CONCURRENCY: usize = 6;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Entry {
    pub ip: Option<String>,
    pub code: Option<String>,
    pub country: Option<String>,
    pub ts: u64,
}

/// One answer per requested host. `source` is honest about where it came from:
/// "cache" · "lookup" · "resolve-failed" · "lookup-failed" · "private"
#[derive(Serialize, Clone, Debug)]
pub struct GeoRes {
    pub input: String,
    pub ip: Option<String>,
    pub code: Option<String>,
    pub country: Option<String>,
    pub source: &'static str,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

static CACHE: OnceLock<RwLock<HashMap<String, Entry>>> = OnceLock::new();
static FILE: OnceLock<PathBuf> = OnceLock::new();

fn cache() -> &'static RwLock<HashMap<String, Entry>> {
    CACHE.get_or_init(|| RwLock::new(HashMap::new()))
}

/// Called once from `lib.rs::setup`: remembers where to persist and loads the cache.
pub fn init(app: &AppHandle) {
    let dir = match app.path().app_data_dir() {
        Ok(d) => d,
        Err(_) => return,
    };
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("geo-cache.json");
    if let Ok(txt) = std::fs::read_to_string(&path) {
        if let Ok(map) = serde_json::from_str::<HashMap<String, Entry>>(&txt) {
            if let Ok(mut c) = cache().write() {
                *c = map;
            }
        }
    }
    let _ = FILE.set(path);
}

fn persist() {
    let Some(path) = FILE.get() else { return };
    let Ok(c) = cache().read() else { return };
    if let Ok(txt) = serde_json::to_string(&*c) {
        let tmp = path.with_extension("part");
        if std::fs::write(&tmp, txt).is_ok() {
            let _ = std::fs::rename(&tmp, path);
        }
    }
}

fn is_private(ip: &IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => {
            let o = v.octets();
            // 100.64.0.0/10 = CGNAT shared address space
            let cgnat = o[0] == 100 && (o[1] & 0xC0) == 0x40;
            v.is_private() || v.is_loopback() || v.is_link_local() || v.is_unspecified() || cgnat
        }
        IpAddr::V6(v) => {
            let seg0 = v.segments()[0];
            // fc00::/7 = unique local, fe80::/10 = link-local
            let ula = (seg0 & 0xFE00) == 0xFC00;
            let link_local = (seg0 & 0xFFC0) == 0xFE80;
            v.is_loopback() || v.is_unspecified() || ula || link_local
        }
    }
}

#[derive(Deserialize)]
struct WhoIs {
    success: Option<bool>,
    country: Option<String>,
    country_code: Option<String>,
}

/// ipwho.is over HTTPS, no key. Returns (code, country).
async fn lookup(client: &reqwest::Client, ip: &str) -> Option<(String, String)> {
    let url = format!("https://ipwho.is/{ip}?fields=success,country,country_code");
    let r = client.get(url).send().await.ok()?;
    let w: WhoIs = r.json().await.ok()?;
    if w.success == Some(false) {
        return None;
    }
    let code = w.country_code?.to_uppercase();
    if code.len() != 2 {
        return None;
    }
    Some((code, w.country.unwrap_or_default()))
}

/// Resolve + geo-locate the given config hosts. Cached, batched and capped:
/// the UI may hand us its whole list, we only ever do real work for the new ones.
#[tauri::command]
pub async fn geo_servers(hosts: Vec<String>) -> Result<Vec<GeoRes>, String> {
    let mut out: Vec<GeoRes> = Vec::with_capacity(hosts.len());
    let mut todo: Vec<String> = Vec::new();
    let t = now();

    for h in hosts.iter().take(MAX_HOSTS * 4) {
        let host = h.trim().to_string();
        if host.is_empty() {
            continue;
        }
        let hit = cache().read().ok().and_then(|c| c.get(&host).cloned());
        match hit {
            Some(e) if t.saturating_sub(e.ts) < TTL_SECS => out.push(GeoRes {
                input: host,
                ip: e.ip,
                code: e.code,
                country: e.country,
                source: "cache",
            }),
            _ => {
                if todo.len() < MAX_HOSTS && !todo.contains(&host) {
                    todo.push(host);
                }
            }
        }
    }
    if todo.is_empty() {
        return Ok(out);
    }

    let client = reqwest::Client::builder()
        .user_agent(crate::probe::UA)
        .timeout(Duration::from_secs(7))
        .no_proxy() // never ask the geo service through a tunnel we are measuring
        .build()
        .map_err(|e| e.to_string())?;

    let jobs = todo.into_iter().map(|host| {
        let client = client.clone();
        async move {
            // 1. host -> IP (literal IPs skip DNS, IPv4 preferred like the dialer)
            let ip = match host.parse::<IpAddr>() {
                Ok(ip) => ip,
                Err(_) => match crate::ping::resolve(&host, 443).await {
                    Ok(a) => a.ip(),
                    Err(_) => {
                        return GeoRes { input: host, ip: None, code: None, country: None, source: "resolve-failed" }
                    }
                },
            };
            if is_private(&ip) {
                return GeoRes { input: host, ip: Some(ip.to_string()), code: None, country: None, source: "private" };
            }
            // 2. IP -> country
            match lookup(&client, &ip.to_string()).await {
                Some((code, country)) => GeoRes {
                    input: host,
                    ip: Some(ip.to_string()),
                    code: Some(code),
                    country: Some(country),
                    source: "lookup",
                },
                None => GeoRes { input: host, ip: Some(ip.to_string()), code: None, country: None, source: "lookup-failed" },
            }
        }
    });

    let done: Vec<GeoRes> = futures_util::stream::iter(jobs)
        .buffer_unordered(CONCURRENCY)
        .collect()
        .await;

    // only cache real answers and "this is a private address" — never a transient failure
    if let Ok(mut c) = cache().write() {
        for r in &done {
            if r.source == "lookup" || r.source == "private" {
                c.insert(
                    r.input.clone(),
                    Entry { ip: r.ip.clone(), code: r.code.clone(), country: r.country.clone(), ts: t },
                );
            }
        }
    }
    persist();
    out.extend(done);
    Ok(out)
}

/// Forget every cached answer (settings -> data).
#[tauri::command]
pub fn geo_clear() -> Result<usize, String> {
    let n = cache().read().map(|c| c.len()).unwrap_or(0);
    if let Ok(mut c) = cache().write() {
        c.clear();
    }
    persist();
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_detection() {
        assert!(is_private(&"192.168.1.1".parse().unwrap()));
        assert!(is_private(&"127.0.0.1".parse().unwrap()));
        assert!(!is_private(&"1.1.1.1".parse().unwrap()));
    }
}
