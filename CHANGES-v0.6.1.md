# PacketYellow v0.6.1 (changes)

## Rust
- speed.rs: removed deprecated `fetch_update` (warning on current toolchains). Replaced by a CAS loop with identical semantics.

## Flags / countries (VPN)
- flags.js rewritten. Every config now gets a country when possible.
- Detection order: config metadata → cached geo lookup → flag emoji in name → country/city/airport code in name (Latin + Persian) → ccTLD / host hint → "unknown".
- Geo lookup is ON by default (opt-out in حفاظت تبلیغات). Whole library is queued, not only the visible page.
- Weak guesses (name/host) render dimmed and are replaced by real geo answers.

## Dashboard
- Jitter is computed only across consecutive received samples (lost packets no longer create fake jitter).
- Verdict uses median instead of average (single spikes no longer flip the status).
- Pause keeps the 90s history; only target/mode change clears it.
- Chart label clarifies axis ceiling vs real max.
- VPN hint follows the same detection as the monitor.

## UI
- All 11 sections rebuilt: consistent header (title, description, actions), grouped sidebar, blocks with short descriptions.
- Guide rewritten: what's new in 0.6, the four numbers, per-section explanations, quick troubleshooting, shortcuts.


## PacketYellow subscription
- Added a one-click **ساب PacketYellow** button in the VPN importer.
- The app adds or refreshes the dedicated public subscription and keeps it in its own group.
- Guide and README now explain the subscription, update behavior, and privacy note.

## Bug-fix pass (post-audit)
- guard.rs `parse_list`: cosmetic rules (`##`, `#@#`, `#?#`, `#$#`) are now rejected on the raw line, before comment stripping. Previously `example.com##.banner` blocked the whole domain.
- speed.rs `windows_proxy_url`: a proxy configured only as `socks=host:port` (or any non-http/https per-protocol entry) is ignored instead of producing an invalid `http://socks=...` URL.
- speed.rs `idle_latency`: stops after 3 consecutive failures (was up to 16 x 6s = ~96s of waiting).
- netinfo.rs `network_diagnose`: "gateway not found" is only reported on Windows (gateway is only collected there). `std::process::Command` import is now Windows-only.
- geo.rs `is_private`: CGNAT 100.64.0.0/10, IPv6 ULA fc00::/7 and link-local fe80::/10 count as private.
- vpn/mod.rs: connect attempts can now be cancelled. A generation counter is bumped by `vpn_disconnect` and by every new connect; the running connect notices it between steps (and during the tunnel checks), kills its cores and returns `CANCELLED`. `vpn_status` no longer waits behind a connect in progress (300 ms timeout).
- ui/main.js: the connect button cancels while connecting; `CANCELLED` is not shown as an error.
- Versions unified to 0.6.1 (package.json, Cargo.toml, tauri.conf.json, main.js header, FALLBACK_VER). CHANGES-v0.6.0 geo-default note corrected.
- Not done: full `cargo check` of the Tauri crate (needs webkit/GTK system libs); `restart()` monitor-click race left as is (harmless).
