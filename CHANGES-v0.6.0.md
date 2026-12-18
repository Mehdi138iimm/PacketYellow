# PacketYellow v0.6.0: change log and status

## Status, stated plainly
- Built on the real v0.5.x source. Nothing that existed was removed.
- **Not compiled.** The sandbox had no Rust toolchain, so `cargo build` / `npm run tauri build` were NOT run. The Rust changes are reviewed by hand only. Run `cargo test` and `npm run tauri build` before shipping.
- **Not run on Windows.** No VPN connect/disconnect, TUN, system proxy, Tray or real blocklist download was exercised.
- The brief covers a very large redesign. This release is a focused pass: a new design layer, new features, and wiring. Items marked "Not done" below are deliberately left for a follow-up.

## New files
- `ui/design.css`: design tokens (colours, spacing, radii, type), component polish, reduce-motion handling, responsive rules. Loaded after `style.css`. It restyles existing markup without renaming any id, class or data attribute.
- `ui/games-meta.js`: stable game ids (slug, with an alias table so renames do not orphan saved selections), a publisher/genre table for well-known titles (only verifiable data), and the icon engine. Icon order: real asset in `ui/assets/games/<id>.svg|png|webp`, then a cached probe, then a generated unique badge. No remote URLs, no per-render requests.
- `ui/flags.js`: country display for VPN configs. Order: explicit metadata, then cached geo answer, then a weak name hint (shown dimmed as a guess), then "کشور نامشخص". Geo lookup was introduced as opt-in here; since v0.6.1 it is **on by default** (opt-out toggle in the protection page).
- `ui/guard.js`: the Ad & Tracker Protection page logic, the collapsible sidebar rail (state in `py:rail`), and the geo re-render hook.
- `src-tauri/src/geo.rs`: `geo_servers` (resolve host, IPv4 preferred, then ipwho.is over HTTPS, no proxy, 7-day disk cache, batched and concurrent-capped) and `geo_clear`.
- `src-tauri/src/guard.rs`: blocklist engine. Curated public sources (StevenBlack, OISD small, AdGuard DNS, URLhaus, StevenBlack fakenews), hosts and plain-domain parsing, allowlist with subdomain coverage, custom entries, domain cap (default 60k, hard max 200k), atomic cache writes, and a failed update keeps the previous good list. Commands: `guard_state`, `guard_save`, `guard_reset`, `guard_update`, `guard_test`.
- `docs/audit/`: the Rust and UI inventories this release was built against.

## Changed files
- `src-tauri/src/lib.rs`: `mod geo; mod guard;`, init calls in setup, 7 new commands registered. The existing 37 are untouched.
- `src-tauri/src/vpn/config.rs` (sing-box, two builders) and `src-tauri/src/vpn/xray.rs`: when protection is active, guard DNS reject rules and route reject rules (sing-box) or a `block` routing rule (Xray) are inserted **after** private/QUIC rules and **before** the Iran bypass. Allowlist rules route to `proxy` ahead of the reject rules. When protection is off, `guard::active()` returns `None` and the generated config is unchanged.
- `ui/index.html`: design.css link, new scripts, new "حفاظت تبلیغات" nav item (in the connection group), `#vHeroFlag` next to the connected name, and the new `#tab-guard` page.
- `ui/main.js`: game cards and profile use real icons, profile shows publisher only when known, VPN rows and hero show the country flag, geo queue hook, and number-key navigation counts only numbered tabs, so the new page does not shift 1-9 / 0.
- `ui/flags.js` (new file) and `ui/guard.js`: the geo switch is opt-in.
- Version bumped to 0.6.0 in `package.json`, `tauri.conf.json`, `Cargo.toml`.

## Preserved (checked against the v0.5.4 audit)
All 37 Tauri commands and all 15 Rust-emitted events are unchanged. All 302 element ids are still present. Every `data-*` hook, the `py:` storage keys, the VPN connect/disconnect/mode/subscription/delay/quota logic, the tray window and its events, and the keyboard shortcuts are unchanged. Live dashboard, site tests, game ping, speed test, DNS, network info, logs, settings and backup/restore all remain.

## Not done (honest list)
- The VPN page is restyled, not re-laid-out into the four-zone structure. The connection card has the new route strip and flag, but the rest of the page is not re-architected.
- Tray (`ui/tray.html`) is not redesigned. It still uses its own styles. It keeps its existing behaviour and events.
- No game icon assets or flag SVG set are shipped. Games show generated badges and countries show emoji or the "unknown" state until assets are added to `ui/assets/`.
- Settings page is not reorganised into grouped, searchable sections.
- Per-domain "disable protection for this domain" is covered by the allowlist. There is no separate toggle.
- Protection changes apply to the next connection. The UI says so.
- Blocking limits: domain-level only. Same-domain ads and in-page clickbait are not blocked, and no HTML is modified.

## Build (Windows)
1. Install Node 20+, Rust stable (MSVC), and the WebView2 runtime.
2. Unzip, open the folder in VS Code, run `npm install`, then `npm run vendor` once.
3. Run `cargo test` inside `src-tauri`, then `npm run tauri dev` to try it.
4. Ship with `npm run tauri build`.
5. Turn protection on in the "حفاظت تبلیغات" page, press update, then reconnect the VPN to apply it.
