//! Ad & Tracker Protection — v0.6.0
//!
//! What it really does: it keeps a de-duplicated domain set built from public
//! filter lists plus the user's own entries, and injects it into the generated
//! core config as DNS + routing *reject* rules (sing-box) or a `block` outbound
//! (Xray). So the blocking happens inside the same tunnel the user is already
//! on — no second DNS proxy, no extra process, no browser extension.
//!
//! What it honestly cannot do (the UI says the same thing):
//!   * ads served from the very same domain as the content (YouTube pre-rolls,
//!     Instagram/Twitter in-feed ads) are not blockable by domain at all
//!   * "clickbait" is usually a *page* on a normal site, so only whole known
//!     low-quality domains can be filtered, not individual articles
//!   * nothing here rewrites page HTML: there is no browser component, so we
//!     never claim to remove elements from a page
//!
//! Lists are fetched over HTTPS from their maintainers and cached on disk. A
//! failed update never destroys the last good copy, and nothing about the
//! user's browsing is ever sent anywhere: filtering is local, by domain.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::{OnceLock, RwLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

/// Hard ceiling, independent of the user setting: a routing rule with millions
/// of domains would make the core slow to start and fat in RAM.
pub const MAX_CAP: usize = 200_000;
pub const DEFAULT_CAP: usize = 60_000;

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/* ----------------------------- sources ----------------------------- */

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    pub id: &'static str,
    pub title: &'static str,
    pub desc: &'static str,
    pub url: &'static str,
    /// which switch turns this list on: ads · trackers · malware · clickbait
    pub kind: &'static str,
    pub license: &'static str,
}

/// Curated, well-known, openly published lists. Each one is in hosts or
/// plain-domain format, both of which `parse_list` understands.
pub const SOURCES: &[Source] = &[
    Source {
        id: "stevenblack",
        title: "StevenBlack · تبلیغات و ردیاب‌ها",
        desc: "فهرست یکپارچه و پرکاربرد (hosts). پوشش خوب با کمترین خرابی سایت.",
        url: "https://raw.githubusercontent.com/StevenBlack/hosts/master/hosts",
        kind: "ads",
        license: "MIT",
    },
    Source {
        id: "oisd-small",
        title: "OISD Small · تبلیغات",
        desc: "فهرست محافظه‌کارانه‌ی OISD؛ کم‌خطرترین گزینه برای خرابی سایت.",
        url: "https://small.oisd.nl/domainswild",
        kind: "ads",
        license: "رایگان برای استفاده‌ی شخصی (oisd.nl)",
    },
    Source {
        id: "adguard-dns",
        title: "AdGuard DNS Filter · ردیاب‌ها",
        desc: "فیلتر DNS رسمی AdGuard؛ تمرکز روی ردیابی و تله‌متری.",
        url: "https://adguardteam.github.io/HostlistsRegistry/assets/filter_1.txt",
        kind: "trackers",
        license: "GPL-3.0 (AdGuard)",
    },
    Source {
        id: "urlhaus",
        title: "URLhaus · دامنه‌های مخرب",
        desc: "دامنه‌های بدافزار و فیشینگ فعال، از abuse.ch.",
        url: "https://urlhaus.abuse.ch/downloads/hostfile/",
        kind: "malware",
        license: "CC0 (abuse.ch)",
    },
    Source {
        id: "fakenews",
        title: "StevenBlack · کلیک‌بیت و شبه‌خبر",
        desc: "نسخه‌ی fakenews همان پروژه: دامنه‌های شناخته‌شده‌ی محتوای بی‌کیفیت.",
        url: "https://raw.githubusercontent.com/StevenBlack/hosts/master/alternates/fakenews/hosts",
        kind: "clickbait",
        license: "MIT",
    },
];

/* ----------------------------- settings ----------------------------- */

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub enabled: bool,
    pub ads: bool,
    pub trackers: bool,
    pub malware: bool,
    pub clickbait: bool,
    /// ids from `SOURCES` the user turned on
    pub lists: Vec<String>,
    /// never blocked, even if a list contains it (sub-domains included)
    pub allowlist: Vec<String>,
    /// always blocked, on top of the lists
    pub custom: Vec<String>,
    pub max_domains: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            enabled: false, // opt-in: it changes generated configs, so the user turns it on
            ads: true,
            trackers: true,
            malware: true,
            clickbait: false,
            lists: vec!["stevenblack".into(), "urlhaus".into()],
            allowlist: vec![],
            custom: vec![],
            max_domains: DEFAULT_CAP,
        }
    }
}

impl Settings {
    fn kind_on(&self, kind: &str) -> bool {
        match kind {
            "ads" => self.ads,
            "trackers" => self.trackers,
            "malware" => self.malware,
            "clickbait" => self.clickbait,
            _ => false,
        }
    }
    fn uses(&self, s: &Source) -> bool {
        self.enabled && self.kind_on(s.kind) && self.lists.iter().any(|i| i.as_str() == s.id)
    }
    fn cap(&self) -> usize {
        self.max_domains.clamp(1_000, MAX_CAP)
    }
}

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct ListMeta {
    pub domains: usize,
    pub updated: u64,
    pub error: Option<String>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ListStatus {
    pub id: &'static str,
    pub title: &'static str,
    pub desc: &'static str,
    pub url: &'static str,
    pub kind: &'static str,
    pub license: &'static str,
    pub enabled: bool,
    pub cached: bool,
    pub domains: usize,
    pub updated: u64,
    pub error: Option<String>,
}

/// Everything the settings page needs in one shot.
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct GuardState {
    pub settings: Settings,
    pub lists: Vec<ListStatus>,
    /// size of the compiled, de-duplicated, allowlist-filtered set
    pub domains: usize,
    /// true when the cap trimmed the set (the UI explains what that means)
    pub capped: bool,
    pub compiled_at: u64,
    pub applies_on_reconnect: bool,
    pub dir: String,
}

/// What the config builders consume. Suffix semantics: a rule for "ads.ex.com"
/// also covers "a.ads.ex.com".
#[derive(Clone, Default)]
pub struct Rules {
    pub block: Vec<String>,
    pub allow: Vec<String>,
}

/* ----------------------------- state ----------------------------- */

struct Inner {
    settings: Settings,
    meta: HashMap<String, ListMeta>,
    compiled: Vec<String>,
    compiled_at: u64,
    capped: bool,
    dir: PathBuf,
}

impl Default for Inner {
    fn default() -> Self {
        Inner {
            settings: Settings::default(),
            meta: HashMap::new(),
            compiled: Vec::new(),
            compiled_at: 0,
            capped: false,
            dir: PathBuf::new(),
        }
    }
}

static G: OnceLock<RwLock<Inner>> = OnceLock::new();
fn g() -> &'static RwLock<Inner> {
    G.get_or_init(|| RwLock::new(Inner::default()))
}

fn list_path_in(base: &PathBuf, id: &str) -> PathBuf {
    base.join("lists").join(format!("{id}.txt"))
}

/// Atomic-ish write: temp file first, then rename, so a crash mid-write can
/// never leave a half list behind.
fn write_atomic(path: &PathBuf, data: &str) -> Result<(), String> {
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("part");
    std::fs::write(&tmp, data).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

/* ----------------------------- parsing ----------------------------- */

fn valid_domain(d: &str) -> bool {
    let d = d.trim_end_matches('.');
    if d.len() < 4 || d.len() > 253 || !d.contains('.') {
        return false;
    }
    if d.parse::<std::net::IpAddr>().is_ok() {
        return false;
    }
    d.split('.').all(|lbl| {
        !lbl.is_empty()
            && lbl.len() <= 63
            && !lbl.starts_with('-')
            && !lbl.ends_with('-')
            && lbl.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    })
}

/// Accepts the three formats our sources actually ship:
///   `0.0.0.0 ads.example.com`  ·  `ads.example.com`  ·  `*.ads.example.com`
/// Comments, localhost noise and anything that is not a domain are dropped.
pub fn parse_list(text: &str) -> Vec<String> {
    let mut out = BTreeSet::new();
    for raw in text.lines() {
        // Cosmetic / scriptlet rules must be rejected on the RAW line, before
        // comment stripping (otherwise "example.com##.banner" would turn into a
        // block of the whole domain "example.com").
        if raw.contains("##") || raw.contains("#@#") || raw.contains("#?#") || raw.contains("#$#") {
            continue;
        }
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        // AdGuard syntax lines we deliberately ignore (we are a DNS/route filter,
        // not a content blocker): exceptions (@@), comments (!), regex (/.../)
        if line.starts_with("@@") || line.starts_with('!') || line.starts_with('/') {
            continue;
        }
        let mut cand = line;
        // hosts format: "<ip> <domain> [more domains]"
        let mut parts = line.split_whitespace();
        if let (Some(first), Some(second)) = (parts.next(), parts.next()) {
            if first.parse::<std::net::IpAddr>().is_ok() {
                for d in std::iter::once(second).chain(parts) {
                    let d = d.trim_start_matches("*.").trim_matches('.');
                    if valid_domain(d) && !is_noise(d) {
                        out.insert(d.to_ascii_lowercase());
                    }
                }
                continue;
            }
            cand = first;
        }
        // AdGuard "||domain^" style
        let cand = cand
            .trim_start_matches("||")
            .trim_end_matches('^')
            .trim_start_matches("*.")
            .trim_matches('.');
        if valid_domain(cand) && !is_noise(cand) {
            out.insert(cand.to_ascii_lowercase());
        }
    }
    out.into_iter().collect()
}

fn is_noise(d: &str) -> bool {
    matches!(d, "localhost" | "localhost.localdomain" | "local" | "broadcasthost" | "ip6-localhost" | "ip6-loopback")
}

/// Normalise one user entry ("https://Ads.Example.com/x" -> "ads.example.com").
pub fn clean_entry(s: &str) -> Option<String> {
    let s = s.trim().to_ascii_lowercase();
    let s = s.split("//").last()?;
    let s = s.split('/').next()?.split('?').next()?;
    let s = s.split('@').last()?.split(':').next()?;
    let s = s.trim_start_matches("*.").trim_matches('.');
    if valid_domain(s) {
        Some(s.to_string())
    } else {
        None
    }
}

/* ----------------------------- compile ----------------------------- */

fn covered_by(domain: &str, allow: &[String]) -> bool {
    allow.iter().any(|a| domain == a || domain.ends_with(&format!(".{a}")))
}

/// Merge every enabled cached list + custom entries, drop the allowlist (and
/// its sub-domains), then trim to the cap. Cheap enough to run on every save.
fn compile(inner: &mut Inner) {
    let s = inner.settings.clone();
    if !s.enabled {
        inner.compiled = Vec::new();
        inner.capped = false;
        inner.compiled_at = now();
        return;
    }
    let allow: Vec<String> = s.allowlist.iter().filter_map(|a| clean_entry(a)).collect();
    let mut set: BTreeSet<String> = BTreeSet::new();

    for src in SOURCES.iter().filter(|x| s.uses(x)) {
        if let Ok(txt) = std::fs::read_to_string(list_path_in(&inner.dir, src.id)) {
            for d in txt.lines() {
                let d = d.trim();
                if !d.is_empty() {
                    set.insert(d.to_string());
                }
            }
        }
    }
    let before_custom = set.len();
    for c in &s.custom {
        if let Some(d) = clean_entry(c) {
            set.insert(d);
        }
    }
    let _ = before_custom;

    let cap = s.cap();
    let mut list: Vec<String> = set.into_iter().filter(|d| !covered_by(d, &allow)).collect();
    inner.capped = list.len() > cap;
    if inner.capped {
        // keep the shortest domains: they are the apex/ad-network ones that
        // matter most, and suffix matching covers their sub-domains anyway
        list.sort_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));
        list.truncate(cap);
        list.sort();
    }
    inner.compiled = list;
    inner.compiled_at = now();
}

/// Used by `vpn/config.rs` and `vpn/xray.rs` while generating a core config.
/// `None` = protection off / nothing compiled, so configs stay byte-identical
/// to v0.5.x when the feature is not used.
pub fn active() -> Option<Rules> {
    let i = g().read().ok()?;
    if !i.settings.enabled || i.compiled.is_empty() {
        return None;
    }
    Some(Rules {
        block: i.compiled.clone(),
        allow: i.settings.allowlist.iter().filter_map(|a| clean_entry(a)).collect(),
    })
}

/* ----------------------------- persistence ----------------------------- */

fn save_settings(inner: &Inner) {
    let p = inner.dir.join("settings.json");
    if let Ok(txt) = serde_json::to_string_pretty(&inner.settings) {
        let _ = write_atomic(&p, &txt);
    }
    let m = inner.dir.join("meta.json");
    if let Ok(txt) = serde_json::to_string(&inner.meta) {
        let _ = write_atomic(&m, &txt);
    }
}

/// Called once from `lib.rs::setup`.
pub fn init(app: &AppHandle) {
    let base = match app.path().app_data_dir() {
        Ok(d) => d.join("guard"),
        Err(_) => return,
    };
    let _ = std::fs::create_dir_all(base.join("lists"));
    let settings = std::fs::read_to_string(base.join("settings.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<Settings>(&t).ok())
        .unwrap_or_default();
    let meta = std::fs::read_to_string(base.join("meta.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<HashMap<String, ListMeta>>(&t).ok())
        .unwrap_or_default();
    if let Ok(mut i) = g().write() {
        i.dir = base;
        i.settings = settings;
        i.meta = meta;
        compile(&mut i);
        let n = i.compiled.len();
        if n > 0 {
            crate::applog::info("guard", format!("محافظت تبلیغات: {n} دامنه از کش خوانده شد"));
        }
    }
}

fn state_now() -> GuardState {
    let i = g().read().expect("guard state");
    let lists = SOURCES
        .iter()
        .map(|s| {
            let m = i.meta.get(s.id).cloned().unwrap_or_default();
            ListStatus {
                id: s.id,
                title: s.title,
                desc: s.desc,
                url: s.url,
                kind: s.kind,
                license: s.license,
                enabled: i.settings.lists.iter().any(|x| x.as_str() == s.id),
                cached: m.domains > 0,
                domains: m.domains,
                updated: m.updated,
                error: m.error.clone(),
            }
        })
        .collect();
    GuardState {
        settings: i.settings.clone(),
        lists,
        domains: i.compiled.len(),
        capped: i.capped,
        compiled_at: i.compiled_at,
        applies_on_reconnect: true,
        dir: i.dir.to_string_lossy().to_string(),
    }
}

/* ----------------------------- commands ----------------------------- */

#[tauri::command]
pub fn guard_state() -> Result<GuardState, String> {
    Ok(state_now())
}

#[tauri::command]
pub fn guard_save(settings: Settings) -> Result<GuardState, String> {
    {
        let mut i = g().write().map_err(|_| "state locked")?;
        let mut s = settings;
        // keep only ids we actually know, and sane numbers
        s.lists.retain(|id| SOURCES.iter().any(|x| x.id == id.as_str()));
        s.lists.sort();
        s.lists.dedup();
        s.allowlist = s.allowlist.iter().filter_map(|a| clean_entry(a)).collect();
        s.allowlist.sort();
        s.allowlist.dedup();
        s.custom = s.custom.iter().filter_map(|a| clean_entry(a)).collect();
        s.custom.sort();
        s.custom.dedup();
        s.max_domains = s.max_domains.clamp(1_000, MAX_CAP);
        i.settings = s;
        compile(&mut i);
        save_settings(&i);
    }
    Ok(state_now())
}

#[tauri::command]
pub fn guard_reset() -> Result<GuardState, String> {
    {
        let mut i = g().write().map_err(|_| "state locked")?;
        i.settings = Settings::default();
        compile(&mut i);
        save_settings(&i);
    }
    Ok(state_now())
}

/// Download every list the user enabled. A list that fails to download keeps
/// its previous cached copy and reports the error next to its name.
#[tauri::command]
pub async fn guard_update() -> Result<GuardState, String> {
    let (settings, settings_dir) = {
        let i = g().read().map_err(|_| "state locked")?;
        (i.settings.clone(), i.dir.clone())
    };
    let wanted: Vec<&Source> = SOURCES
        .iter()
        .filter(|s| settings.lists.iter().any(|x| x.as_str() == s.id))
        .collect();
    if wanted.is_empty() {
        return Ok(state_now());
    }
    let client = reqwest::Client::builder()
        .user_agent(crate::probe::UA)
        .timeout(Duration::from_secs(45))
        .build()
        .map_err(|e| e.to_string())?;

    for s in wanted {
        let res: Result<Vec<String>, String> = async {
            let r = client.get(s.url).send().await.map_err(|e| e.to_string())?;
            if !r.status().is_success() {
                return Err(format!("HTTP {}", r.status().as_u16()));
            }
            let txt = r.text().await.map_err(|e| e.to_string())?;
            let domains = parse_list(&txt);
            if domains.len() < 10 {
                return Err("پاسخ سرور فهرست معتبری نبود".into());
            }
            Ok(domains)
        }
        .await;

        let mut i = g().write().map_err(|_| "state locked")?;
        match res {
            Ok(domains) => {
                let n = domains.len();
                let body = domains.join("\n");
                let path = list_path_in(&settings_dir, s.id);
                drop(i);
                let werr = write_atomic(&path, &body).err();
                i = g().write().map_err(|_| "state locked")?;
                i.meta.insert(s.id.to_string(), ListMeta { domains: n, updated: now(), error: werr.clone() });
                if werr.is_none() {
                    crate::applog::info("guard", format!("فهرست {} به‌روز شد · {n} دامنه", s.id));
                }
            }
            Err(e) => {
                // previous cache stays exactly where it was
                let keep = i.meta.get(s.id).cloned().unwrap_or_default();
                i.meta.insert(
                    s.id.to_string(),
                    ListMeta { domains: keep.domains, updated: keep.updated, error: Some(e.clone()) },
                );
                crate::applog::warn("guard", format!("فهرست {} به‌روز نشد: {e}", s.id));
            }
        }
        compile(&mut i);
        save_settings(&i);
    }
    Ok(state_now())
}

/// Is this exact domain blocked by the current set? Powers the "test a domain"
/// field, so the user can verify the feature instead of trusting a switch.
#[tauri::command]
pub fn guard_test(domain: String) -> Result<serde_json::Value, String> {
    let d = clean_entry(&domain).ok_or("دامنه‌ی معتبر نیست")?;
    let i = g().read().map_err(|_| "state locked")?;
    let allow: Vec<String> = i.settings.allowlist.iter().filter_map(|a| clean_entry(a)).collect();
    let allowed = covered_by(&d, &allow);
    // suffix match, exactly like the generated rules behave
    let hit = !allowed
        && i.compiled.iter().any(|b| d == *b || d.ends_with(&format!(".{b}")));
    Ok(serde_json::json!({
        "domain": d,
        "blocked": hit && i.settings.enabled,
        "allowlisted": allowed,
        "enabled": i.settings.enabled,
        "setSize": i.compiled.len(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hosts_and_plain_formats() {
        let txt = "# comment\n0.0.0.0 ads.example.com\n127.0.0.1 localhost\ntracker.example.net\n*.wild.example.org\n||adguard.example.io^\n@@not.blocked.com\n0.0.0.0 a.com b.com\n";
        let v = parse_list(txt);
        assert!(v.contains(&"ads.example.com".to_string()));
        assert!(v.contains(&"tracker.example.net".to_string()));
        assert!(v.contains(&"wild.example.org".to_string()));
        assert!(v.contains(&"adguard.example.io".to_string()));
        assert!(v.contains(&"a.com".to_string()) && v.contains(&"b.com".to_string()));
        assert!(!v.iter().any(|d| d == "localhost" || d == "not.blocked.com"));
    }

    #[test]
    fn entry_cleaning() {
        assert_eq!(clean_entry(" HTTPS://Ads.Example.com/path?x=1 ").unwrap(), "ads.example.com");
        assert_eq!(clean_entry("*.x.co").unwrap(), "x.co");
        assert_eq!(clean_entry("1.2.3.4"), None);
        assert_eq!(clean_entry("notadomain"), None);
    }

    #[test]
    fn allowlist_covers_subdomains() {
        let allow = vec!["example.com".to_string()];
        assert!(covered_by("ads.example.com", &allow));
        assert!(covered_by("example.com", &allow));
        assert!(!covered_by("notexample.com", &allow));
    }

    #[test]
    fn settings_gate_lists() {
        let mut s = Settings::default();
        s.enabled = true;
        let sb = SOURCES.iter().find(|x| x.id == "stevenblack").unwrap();
        assert!(s.uses(sb));
        s.ads = false;
        assert!(!s.uses(sb)); // kind switch off = list unused even if selected
    }
}

/* ----------------------------- core-config helpers ----------------------------- */

/// sing-box: DNS rules + route rules for the current block set.
/// Allowlisted names are sent to their normal path BEFORE the reject rules, so an
/// allow entry under a blocked parent (block "x.com", allow "ok.x.com") still works.
pub fn singbox_rules(g: &Rules, dns: &mut Vec<serde_json::Value>, route: &mut Vec<serde_json::Value>) {
    if !g.allow.is_empty() {
        dns.push(serde_json::json!({ "domain_suffix": g.allow, "server": "dns-remote" }));
        route.push(serde_json::json!({ "domain_suffix": g.allow, "outbound": "proxy" }));
    }
    if !g.block.is_empty() {
        dns.push(serde_json::json!({ "domain_suffix": g.block, "action": "reject" }));
        route.push(serde_json::json!({ "domain_suffix": g.block, "action": "reject" }));
    }
}

/// Xray: routing rules in the same order (allow first, then block -> the existing
/// "block" blackhole outbound). Uses domain: matchers, which include sub-domains.
pub fn xray_rules(g: &Rules) -> Vec<serde_json::Value> {
    let mut out = Vec::new();
    if !g.allow.is_empty() {
        let d: Vec<String> = g.allow.iter().map(|x| format!("domain:{x}")).collect();
        out.push(serde_json::json!({ "type": "field", "domain": d, "outboundTag": "proxy" }));
    }
    if !g.block.is_empty() {
        let d: Vec<String> = g.block.iter().map(|x| format!("domain:{x}")).collect();
        out.push(serde_json::json!({ "type": "field", "domain": d, "outboundTag": "block" }));
    }
    out
}
