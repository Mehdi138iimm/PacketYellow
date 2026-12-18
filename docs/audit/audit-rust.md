# PacketYellow v0.5.3 Rust-side audit

**Scope audited:** `src-tauri/src/**/*.rs`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/capabilities/default.json`, and `src-tauri/build.rs` under the extracted tree. The Rust tree reports package/config version `0.5.4` even though the requested source-tree directory is named `v0.5.3`.

## 1. Tauri commands

There are **37 `#[tauri::command]` functions**. There are **37 entries in `tauri::generate_handler!` in `src-tauri/src/lib.rs`**. Cross-check: **no attribute-only command and no registered-only command; names and module paths match exactly.** `AppHandle` and `State<'_, ...>` arguments are Tauri-injected and are still included below because they are part of the exact Rust signature.

### `ping` (`src-tauri/src/ping.rs`)

- `ping_host` — `pub async fn ping_host(host: String, port: Option<u16>, count: Option<u32>) -> Result<PingStats, String>` (line 77)
- `ping_many` — `pub async fn ping_many(targets: Vec<Target>, count: Option<u32>) -> Vec<PingStats>` (line 92)
- `steam_servers` — `pub async fn steam_servers() -> Result<Vec<SteamServer>, String>` (line 131)

### `sites` (`src-tauri/src/sites.rs`)

- `check_sites` — `pub async fn check_sites(urls: Vec<String>) -> Result<Vec<SiteResult>, String>` (line 153)

### `dns` (`src-tauri/src/dns.rs`)

- `dns_benchmark` — `pub async fn dns_benchmark(resolvers: Vec<Resolver>, domains: Option<Vec<String>>, rounds: Option<u32>) -> Vec<DnsResult>` (line 116)

### `speed` (`src-tauri/src/speed.rs`)

- `speed_test` — `pub async fn speed_test(app: AppHandle, budget_mb: Option<u32>) -> Result<SpeedResult, String>` (line 297)
- `speed_cancel` — `pub fn speed_cancel()` (line 282); return type is `()`.

### `netinfo` (`src-tauri/src/netinfo.rs`)

- `network_info` — `pub async fn network_info() -> Result<NetInfo, String>` (line 599)
- `network_diagnose` — `pub async fn network_diagnose() -> Result<NetworkActionResult, String>` (line 846)
- `network_repair` — `pub async fn network_repair() -> Result<NetworkActionResult, String>` (line 871)
- `net_signature` — `pub async fn net_signature() -> Result<NetSig, String>` (line 940)

### `monitor` (`src-tauri/src/monitor.rs`)

- `start_monitor` —
  ```rust
  pub async fn start_monitor(
      app: AppHandle,
      state: State<'_, MonitorState>,
      host: String,
      port: Option<u16>,
      interval_ms: Option<u64>,
      mode: Option<String>,
      url: Option<String>,
  ) -> Result<(), String>
  ```
  (line 55)
- `stop_monitor` — `pub fn stop_monitor(state: State<'_, MonitorState>) -> Result<(), String>` (line 118)

### `applog` (`src-tauri/src/applog.rs`)

- `get_logs` — `pub fn get_logs() -> Vec<Entry>` (line 49)
- `clear_logs` — `pub fn clear_logs()` (line 54); return type is `()`.
- `log_from_ui` — `pub fn log_from_ui(level: String, src: String, msg: String)` (line 62); return type is `()`.

### `gameping` (`src-tauri/src/gameping.rs`)

- `game_live_start` — `pub async fn game_live_start(app: AppHandle, state: State<'_, LiveState>, session: u64, targets: Vec<LiveTarget>, interval_ms: Option<u64>) -> Result<Vec<Resolved>, String>` (line 217)
- `game_live_stop` — `pub fn game_live_stop(state: State<'_, LiveState>) -> Result<(), String>` (line 266)
- `game_probe` — `pub async fn game_probe(host: String, port: Option<u16>, method: Option<String>) -> Result<ProbeRes, String>` (line 284)

### `vpn` (`src-tauri/src/vpn/mod.rs`)

- `vpn_connect` — `pub async fn vpn_connect(app: AppHandle, state: State<'_, VpnState>, raw: String, opts: Option<config::Opts>) -> Result<Status, String>` (line 503)
- `vpn_disconnect` — `pub async fn vpn_disconnect(app: AppHandle, state: State<'_, VpnState>) -> Result<(), String>` (line 695)
- `vpn_status` — `pub async fn vpn_status(state: State<'_, VpnState>) -> Result<Option<Status>, String>` (line 706)
- `vpn_check` — `pub async fn vpn_check(state: State<'_, VpnState>) -> Result<Check, String>` (line 831)
- `vpn_delay_test` — `pub async fn vpn_delay_test(app: AppHandle, state: State<'_, VpnState>, links: Vec<String>, url: Option<String>, timeout_ms: Option<u32>) -> Result<Vec<DelayRes>, String>` (line 1010)
- `vpn_inspect` — `pub fn vpn_inspect(raw: String) -> Result<Value, String>` (line 1055)
- `vpn_parse` — `pub fn vpn_parse(text: String) -> Vec<ParseItem>` (line 1069)
- `vpn_fetch_sub` — `pub async fn vpn_fetch_sub(state: State<'_, VpnState>, url: String) -> Result<SubResult, String>` (line 1115)
- `vpn_core_info` — `pub async fn vpn_core_info(app: AppHandle) -> Result<cores::CoreInfo, String>` (line 1178)
- `vpn_core_download` — `pub async fn vpn_core_download(app: AppHandle, state: State<'_, VpnState>) -> Result<cores::CoreInfo, String>` (line 1184)
- `vpn_open_core_dir` — `pub fn vpn_open_core_dir(app: AppHandle) -> Result<(), String>` (line 1207)
- `vpn_restore_proxy` — `pub async fn vpn_restore_proxy(state: State<'_, VpnState>) -> Result<String, String>` (line 1275)
- `vpn_proxy_info` — `pub async fn vpn_proxy_info() -> Result<String, String>` (line 1284)
- `vpn_kill_leftovers` — `pub async fn vpn_kill_leftovers(app: AppHandle, state: State<'_, VpnState>) -> Result<usize, String>` (line 1290)

### `sys` (`src-tauri/src/sys.rs`)

- `app_info` — `pub fn app_info(app: AppHandle) -> AppInfo` (line 31)
- `app_relaunch_admin` — `pub async fn app_relaunch_admin(app: AppHandle) -> Result<(), String>` (line 44)
- `check_update` — `pub async fn check_update(app: AppHandle) -> Result<UpdateInfo, String>` (line 213)

### `tray` (`src-tauri/src/tray.rs`)

- `tray_action` — `pub fn tray_action(app: AppHandle, action: String)` (line 198); return type is `()`.

Registration is in `lib.rs` lines 41–81, in this order: `ping_host`, `ping_many`, `steam_servers`, `check_sites`, `dns_benchmark`, `speed_test`, `speed_cancel`, `network_info`, `network_diagnose`, `network_repair`, `net_signature`, `start_monitor`, `stop_monitor`, `get_logs`, `clear_logs`, `log_from_ui`, `game_live_start`, `game_live_stop`, `game_probe`, all 15 VPN commands above, `app_info`, `app_relaunch_admin`, `check_update`, `tray_action`.

## 2. Rust-emitted Tauri events

The following are all Rust `emit`/`emit_to` calls found in `src-tauri/src/**/*.rs`. Event names emitted only by the frontend (for example `tray://error`, `tray://refresh`, `tray://select`, `tray://mode`, `tray://best`, and `tray://test`) are not Rust-emitted events and are not included.

| Event | Payload / exact JS shape | File and trigger |
|---|---|---|
| `speed://progress` | `Progress { phase: &'static str, mbps: f64, pct: f64, latency_ms: Option<f64> }`; `camelCase` => `{phase, mbps, pct, latencyMs}` | `speed.rs:134`, via `emit`; latency phase samples, download/upload phase progress, initial upload, and final `done`.
| `log://entry` | `Entry { ts: u64, level: &'static str, src: String, msg: String }`; no rename rule => `{ts, level, src, msg}` | `applog.rs:40`; every `push`/`info`/`warn`/`error`, including UI-originated logs and panic hook logs.
| `game://tick` | `LiveTick { session: u64, ts: u64, samples: Vec<LiveSample> }`, `LiveSample { id: String, rtt: Option<f64> }`; `camelCase` leaves `{session, ts, samples:[{id,rtt}]}` | `gameping.rs:255`; each live-monitor interval after parallel probes.
| `monitor://tick` | `Tick { ts: u64, rtt_ms: Option<f64>, key: String }`; `camelCase` => `{ts, rttMs, key}` | `monitor.rs:85` HTTP mode and `monitor.rs:105` TCP mode; each interval, with `rttMs:null` on failure.
| `vpn://core` | `Progress { core: &'static str, pct: f64, mb: f64 }`; `{core,pct,mb}` | `vpn/cores.rs:242`; every download progress increase of at least one percentage point while downloading Xray or sing-box.
| `vpn://step` | `json!({"n": n, "text": text})` where `n: u8`, `text: String`; JS `{n,text}` | `vpn/mod.rs:376`; connection progress steps 1–4.
| `vpn://state` | `StateEvent { status: Option<Status>, error: Option<String> }`; `camelCase` => `{status: Status|null, error: string|null}`. `Status` shape is listed in §3. | `vpn/mod.rs:403`; after verified connect, disconnect, or crash/error teardown.
| `vpn://warn` | `String` | `vpn/mod.rs:619`; system-proxy setup failed after the tunnel itself was verified.
| `vpn://check` | `Check { delay_ms: Option<u32>, ip: Option<String>, loc: Option<String>, colo: Option<String>, error: Option<String> }`; `camelCase` => `{delayMs,ip,loc,colo,error}` | `vpn/mod.rs:683`; asynchronous post-connect exit-IP/Cloudflare trace and delay check.
| `vpn://stats` | `Traffic { up: u64, down: u64, up_total: u64, down_total: u64 }`; `camelCase` => `{up,down,upTotal,downTotal}` | `vpn/mod.rs:743` sing-box Clash `/traffic` stream and `vpn/mod.rs:770` Xray `/debug/vars`; once per received update/second.
| `vpn://delay` | `DelayRes { index: usize, delay_ms: Option<u32>, error: Option<String> }`; `camelCase` => `{index,delayMs,error}` | `vpn/mod.rs:855` parse/setup failures, `:931` sing-box test results, `:992` Xray test results; streamed for each link.
| `traymenu://open` | unit `()` => null/empty payload | `tray.rs:136`; popup was positioned, shown and focused after right-click.
| `tray://toggle` | unit `()` => null/empty payload | `tray.rs:204`; tray popup `tray_action("toggle")`, forwarded to `main`.
| `tray://goto` | `String` | `tray.rs:212`; tray popup action starts with `goto:`.
| `tray://vpn` | `TrayState { state: &'static str, tip: String }`; no rename rule => `{state,tip}`. `state` is exactly `"off"`, `"busy"`, or `"on"`. | `tray.rs:231`; every `tray::set` call, including connect/disconnect/failure state changes.

## 3. Serde structs crossing the JS boundary

There are **36 serde-derived structs used as command inputs/outputs or event payloads**. There are **no serde-derived enums**. All `#[serde(rename_all = "camelCase")]` fields below are emitted/accepted with camelCase names; fields with no rename rule use the literal Rust field name. `#[serde(skip)]` fields in `Profile` do not cross to JS. One additional serde struct, `vpn/sysproxy.rs::Prev`, is internal disk persistence only and is not a JS-boundary type; it is documented in §6.

### Inputs and outputs

- `applog.rs:14` `Entry` (`Serialize`, no rename): `ts: u64`, `level: &'static str`, `src: String`, `msg: String`.
- `dns.rs:13` `Resolver` (`Deserialize`, no rename): `name: String`, `ip: String`.
- `dns.rs:21` `DnsResult` (`Serialize`, `rename_all=camelCase`): `name: String`, `ip: String`, `ok: bool`, `avg_ms: Option<f64>`, `min_ms: Option<f64>`, `median_ms: Option<f64>`, `success_pct: f64`, `answers: Vec<String>`, `filtered: Option<bool>`, `error: Option<String>`; JS names: `avgMs`, `minMs`, `medianMs`, `successPct`.
- `gameping.rs:179` `LiveTarget` (`Deserialize`, `camelCase`): `id: String`, `host: String`, `port: Option<u16>`, `method: Option<String>`; JS names unchanged.
- `gameping.rs:188` `Resolved` (`Serialize`, `camelCase`): `id: String`, `ip: Option<String>`, `method: String`, `error: Option<String>`.
- `gameping.rs:197` `LiveSample` (`Serialize`, `camelCase`): `id: String`, `rtt: Option<f64>`.
- `gameping.rs:204` `LiveTick` (`Serialize`, `camelCase`): `session: u64`, `ts: u64`, `samples: Vec<LiveSample>`.
- `gameping.rs:275` `ProbeRes` (`Serialize`, `camelCase`): `ip: Option<String>`, `method: String`, `ms: Option<f64>`, `error: Option<String>`.
- `monitor.rs:20` `Tick` (`Serialize`, `camelCase`): `ts: u64`, `rtt_ms: Option<f64>`, `key: String`; JS `rttMs`.
- `netinfo.rs:16` `NetworkActionResult` (`Serialize`, `camelCase`): `summary: String`, `problem: bool`, `repairable: bool`, `details: Vec<String>`.
- `netinfo.rs:25` `Iface` (`Serialize`, `camelCase`): `name: String`, `desc: Option<String>`, `ip: String`, `v6: bool`, `loopback: bool`, `netmask: Option<String>`, `primary: bool`, `vpn: bool`, `kind: String`, `mac: Option<String>`, `speed: Option<String>`, `mtu: Option<u32>`, `gateway: Option<String>`.
- `netinfo.rs:43` `Wifi` (`Serialize`, `camelCase`): `ssid: Option<String>`, `signal: Option<String>`, `radio: Option<String>`, `channel: Option<String>`, `rate: Option<String>`, `auth: Option<String>`.
- `netinfo.rs:54` `Geo` (`Serialize`, `camelCase`): `ip: Option<String>`, `isp: Option<String>`, `org: Option<String>`, `asn: Option<String>`, `country: Option<String>`, `country_code: Option<String>`, `region: Option<String>`, `city: Option<String>`, `timezone: Option<String>`, `proxy: Option<bool>`, `hosting: Option<bool>`, `mobile: Option<bool>`, `operator_fa: Option<String>`, `asn_kind: Option<String>`, `sources: Vec<String>`; JS `countryCode`, `operatorFa`, `asnKind`.
- `netinfo.rs:76` `NetInfo` (`Serialize`, `camelCase`): `interfaces: Vec<Iface>`, `primary_ip: Option<String>`, `primary_iface: Option<String>`, `primary_desc: Option<String>`, `gateway: Option<String>`, `mac: Option<String>`, `link_speed: Option<String>`, `mtu: Option<u32>`, `wifi: Option<Wifi>`, `hotspot: Option<String>`, `public_ip: Option<String>`, `public_ip6: Option<String>`, `location: Option<String>`, `colo: Option<String>`, `warp: Option<String>`, `http: Option<String>`, `tls: Option<String>`, `isp: Option<String>`, `org: Option<String>`, `asn: Option<String>`, `operator_fa: Option<String>`, `asn_kind: Option<String>`, `country: Option<String>`, `country_code: Option<String>`, `region: Option<String>`, `city: Option<String>`, `timezone: Option<String>`, `proxy: Option<bool>`, `hosting: Option<bool>`, `mobile: Option<bool>`, `geo_sources: Vec<String>`, `direct: Option<Geo>`, `system_proxy: Option<String>`, `pac_url: Option<String>`, `dns_servers: Vec<String>`, `vpn: bool`, `vpn_type: Option<String>`, `vpn_reasons: Vec<String>`, `cgnat: bool`, `notes: Vec<String>`. JS names are camelCase, e.g. `primaryIp`, `publicIp6`, `geoSources`, `dnsServers`, `vpnType`, `vpnReasons`.
- `netinfo.rs:904` `NetSig` (`Serialize`, `camelCase`): `sig: String`, `hint_vpn: bool`; JS `hintVpn`.
- `ping.rs:82` `Target` (`Deserialize`, no rename): `name: String`, `host: String`, `port: u16`, `method: Option<String>` with `#[serde(default)]` on `method`.
- `ping.rs:123` `SteamServer` (`Serialize`, no rename): `dc: String`, `host: String`, `port: u16`.
- `sites.rs:13` `SiteResult` (`Serialize`, `camelCase`): `input: String`, `url: String`, `host: String`, `ip: Option<String>`, `ok: bool`, `state: String`, `status: Option<u16>`, `dns_ms: Option<f64>`, `ping_ms: Option<f64>`, `http_ms: Option<f64>`, `rtt_ms: Option<f64>`, `final_url: Option<String>`, `note: Option<String>`, `error: Option<String>`; JS names `dnsMs`, `pingMs`, `httpMs`, `rttMs`, `finalUrl`.
- `speed.rs:115` `SpeedResult` (`Serialize`, `camelCase`): `download_mbps: f64`, `upload_mbps: f64`, `latency_ms: Option<f64>`, `jitter_ms: Option<f64>`, `loaded_latency_ms: Option<f64>`, `colo: Option<String>`, `data_mb: f64`, `cancelled: bool`, `warnings: Vec<String>`, `through_proxy: bool`; JS `downloadMbps`, `uploadMbps`, `latencyMs`, `jitterMs`, `loadedLatencyMs`, `dataMb`, `throughProxy`.
- `stats.rs:6` `PingStats` (`Serialize`, `camelCase`): `name: String`, `host: String`, `port: u16`, `ip: String`, `sent: u32`, `received: u32`, `loss_pct: f64`, `min_ms: Option<f64>`, `avg_ms: Option<f64>`, `median_ms: Option<f64>`, `max_ms: Option<f64>`, `jitter_ms: Option<f64>`, `samples: Vec<Option<f64>>`, `note: Option<String>`, `error: Option<String>`; JS `lossPct`, `minMs`, `avgMs`, `medianMs`, `maxMs`, `jitterMs`.
- `sys.rs:7` `AppInfo` (`Serialize`, `camelCase`): `version: String`, `os: &'static str`, `arch: &'static str`, `admin: bool`, `exe: String`.
- `sys.rs:93` `UpdateInfo` (`Serialize`, `camelCase`): `current: String`, `latest: Option<String>`, `url: String`, `prerelease: bool`, `newer: bool`, `current_channel: Option<&'static str>`, `source: &'static str`; JS `currentChannel`.
- `vpn/config.rs:32` `Opts` (`Deserialize`, `camelCase`, `default`): `mode: String`, `port: u16`, `bypass_iran: bool`, `remote_dns: String`, `direct_dns: String`, `block_quic: bool`, `allow_lan: bool`, `fragment: bool`; JS input names `mode`, `port`, `bypassIran`, `remoteDns`, `directDns`, `blockQuic`, `allowLan`, `fragment`. Missing fields use `Opts::default`.
- `vpn/cores.rs:100` `CoreInfo` (`Serialize`, `camelCase`): `path: Option<String>`, `version: Option<String>`, `xray_path: Option<String>`, `xray_version: Option<String>`, `dir: String`, `can_download: bool`; JS `xrayPath`, `xrayVersion`, `canDownload`.
- `vpn/link.rs:11` `Profile` (`Serialize`, `camelCase`): `name: String`, `proto: String`, `host: String`, `port: u16`, `net: String`, `sec: String`, `raw: String`, `detail: Value`, `outbound: Value`, `xray: Value`, `engine: String`; **`outbound` and `xray` have `#[serde(skip)]`, so they are not serialized to JS**. JS gets `name`, `proto`, `host`, `port`, `net`, `sec`, `raw`, `detail`, `engine`.
- `vpn/mod.rs:86` `Status` (`Serialize`, `camelCase`): `connected: bool`, `name: String`, `proto: String`, `host: String`, `port: u16`, `mode: String`, `local_port: u16`, `since: u64`, `system_proxy: bool`, `raw: String`, `engine: String`, `delay_ms: Option<u32>`; JS `localPort`, `systemProxy`, `delayMs`.
- `vpn/mod.rs:105` `StateEvent` (`Serialize`, `camelCase`): `status: Option<Status>`, `error: Option<String>`.
- `vpn/mod.rs:712` `Traffic` (`Serialize`, `camelCase`): `up: u64`, `down: u64`, `up_total: u64`, `down_total: u64`; JS `upTotal`, `downTotal`.
- `vpn/mod.rs:779` `Check` (`Serialize`, `camelCase`): `delay_ms: Option<u32>`, `ip: Option<String>`, `loc: Option<String>`, `colo: Option<String>`, `error: Option<String>`; JS `delayMs`.
- `vpn/mod.rs:841` `DelayRes` (`Serialize`, `camelCase`): `index: usize`, `delay_ms: Option<u32>`, `error: Option<String>`; JS `delayMs`.
- `vpn/mod.rs:1061` `ParseItem` (`Serialize`, `camelCase`): `ok: bool`, `profile: Option<link::Profile>`, `error: Option<String>`, `raw: String`.
- `vpn/mod.rs:1081` `SubInfo` (`Serialize`, `camelCase`): `upload: Option<u64>`, `download: Option<u64>`, `total: Option<u64>`, `expire: Option<u64>`.
- `vpn/mod.rs:1090` `SubResult` (`Serialize`, `camelCase`): `items: Vec<ParseItem>`, `info: Option<SubInfo>`, `title: Option<String>`.
- `tray.rs:39` `TrayState` (`Serialize`, no rename): `state: &'static str`, `tip: String`.
- `speed.rs:106` `Progress` (`Serialize`, `camelCase`): `phase: &'static str`, `mbps: f64`, `pct: f64`, `latency_ms: Option<f64>`; JS `latencyMs`.
- `vpn/cores.rs:128` `Progress` (`Serialize`, no rename): `core: &'static str`, `pct: f64`, `mb: f64`.

## 4. VPN subsystem deep dive (`src-tauri/src/vpn/*`)

### Connection establishment and state machine

State is `VpnState` in `vpn/mod.rs:57–61`: `run: tokio::sync::Mutex<Option<Running>>` plus a `test` mutex. `Running` stores an ID, stop/done oneshot channels, auxiliary task handles, and the serialized `Status`. There is no Rust `enum` for connection states; the effective status values are `Status.connected: bool` and `Status.mode`:

- connection states/events: `vpn://state` with `status: null` for disconnected/error, or `status.connected=true` for verified connection; tray states are `off`, `busy`, `on`.
- mode values accepted by `connect_inner`: `"proxy"` (System Proxy), `"tun"` (whole-system TUN), and `"local"` (only local SOCKS/HTTP port). Invalid values are normalized to `"proxy"` in `vpn/mod.rs:529–530`.
- human labels are `mode_fa` in `vpn/mod.rs:379–386`: `tun` => `TUN`, `local` => `فقط پورت`, anything else => `پروکسی سیستم`.

Exact connect path:

1. Command `vpn_connect` (`vpn/mod.rs:503`) sets tray Busy and calls `connect_inner`.
2. `connect_inner` (`vpn/mod.rs:512`) applies `Opts::default`, resolves automatic port 0 to `config::DEFAULT_PORT` (2080), calls `link::parse_link`, locates Xray/sing-box via `cores::find`, validates mode, admin requirement for Windows TUN, and local port range.
3. It locks `state.run`; if a previous `Running` exists, `stop_running` sends its stop signal, waits up to four seconds, aborts auxiliary loops, and restores the system proxy if needed.
4. It calls `kill_leftovers` if TUN or the requested port is occupied, verifies port availability, and obtains `cores::data_dir`.
5. `start_cores` (`vpn/mod.rs:426`) reads pre-TUN system DNS with `system_dns`, prepares Xray or sing-box JSON, writes it with `write_cfg`, spawns the executable with `spawn_core`, and waits for readiness (`wait_port` for Xray; `wait_ready` against sing-box Clash API).
6. Xray profiles use `xray::build`; if TUN and the Xray server is a domain, `ping::resolve` resolves it and `xray::pin_server_ip` replaces only the dial address while retaining SNI/Host/authority. TUN adds a sing-box front-end via `config::build_tun_front`.
7. `connect_inner` verifies a real HTTP request through the shared local port with `verify` (`http_via` to `TEST_URL`/`TEST_URL2`). This is before reporting connected. For TUN it additionally calls `verify_system` with a direct/no-proxy request.
8. For `proxy` mode only, `sysproxy::set` is called in a blocking task. Failure emits `vpn://warn` but leaves the verified local tunnel usable. `local` mode does not modify system proxy.
9. It constructs `Status`, starts the child-wait task (one dead core tears down the whole connection), starts `traffic_loop` and asynchronous `check`, stores `Running`, and calls `emit_state` (`vpn://state`).

### Disconnect, health, delay, stats, subscriptions

- **Disconnect:** `vpn_disconnect` (`mod.rs:695`) takes `state.run`, calls `stop_running`; `stop_running` sends the stop oneshot, waits for `done`, aborts aux tasks, then calls `sysproxy::restore` when `status.system_proxy` is true. It emits a disconnected state.
- **Core health:** child wait task created in `connect_inner` watches all core children with `select_all`; any child exit kills the remaining children, clears PIDs, extracts recent logs, emits a disconnected `vpn://state` with an explanatory error. Startup readiness is `wait_port` (Xray TCP listener) or `wait_ready` (sing-box Clash `/version`); traffic verification is `verify`, and TUN system verification is `verify_system`.
- **Health/status command:** `vpn_status` returns the in-memory `Option<Status>`. `vpn_check` calls `check` on the connected local port. `check` measures proxy HTTP delay and requests Cloudflare `/cdn-cgi/trace`, parsing `ip`, `loc`, and `colo`.
- **Latency/ping test:** `vpn_delay_test` (`mod.rs:1010`) parses links, groups Xray and sing-box outbounds, starts throw-away cores using `test_xray`/`test_singbox`, uses Xray local `http_via` or sing-box Clash `/proxies/<tag>/delay`, limits concurrency to eight via `run_limited`, and emits each `DelayRes` as `vpn://delay`.
- **Stats/traffic counters:** `traffic_loop` dispatches to `clash_traffic` or `xray_traffic`. `clash_traffic` consumes the sing-box Clash `/traffic` NDJSON stream and accumulates `up_total/down_total`; Xray polls `/debug/vars` and reads `stats.outbound.proxy.uplink/downlink`, deriving deltas from the previous sample. Both emit `vpn://stats` once per update/second.
- **Subscription update:** `vpn_fetch_sub` (`mod.rs:1115`) validates HTTP(S), tries the active tunnel first, then system-default proxy, then `no_proxy`; reads `subscription-userinfo` (`upload`, `download`, `total`, `expire`) and `profile-title` (including `base64:`), parses the body with `vpn_parse`/`link::split_text`, and returns `SubResult`.
- **Core download/update:** `vpn_core_download` (`mod.rs:1184`) refuses while connected or delay-testing, downloads Xray then sing-box through `cores::download`, emits `vpn://core`, extracts the zip into the app data `core` directory, and returns `CoreInfo`.

### `config.rs`, `link.rs`, `xray.rs`, `sysproxy.rs`, `cores.rs`

- `config.rs`: `Opts` is the JS input settings object; `dns_server`, `tun_direct_dns`, `tun_inbound`, `build_tun_front`, `build`, and `build_test` produce sing-box JSON. `IR_DIRECT` is the hard-coded direct suffix list.
- `link.rs`: `split_text` accepts newline text or base64 subscription text; `parse_uri` is hand-written for userinfo, IPv6, query, path and fragment; `parse_link` combines `parse_singbox` and `xray::parse`, preferring Xray when both work. Supported sing-box protocol schemes are `vless`, `vmess` (base64 JSON or URI), `trojan`, `ss`, `hysteria2`/`hy2`, `hysteria`, `tuic`, `socks`/`socks5`; `wireguard`/`wg` and `ssr` explicitly reject as unsupported. Xray parser supports `vless`, `vmess`, `trojan`, `ss`, `socks`/`socks5`; XHTTP/splithttp is Xray-only, while h2/quic/kcp/mKCP and insecure TLS are routed to sing-box when possible.
- `xray.rs`: `stream` maps V2Ray transport/security query values into Xray `streamSettings`; `parse` builds Xray protocol outbounds; `prep` tags an outbound and adds `sockopt.domainStrategy=UseIPv4v6`, optionally `dialerProxy=frag`; `xray_dns` maps direct DNS input to Xray DNS server forms; `build` creates the running Xray config; `build_test` creates delay-test config.
- `sysproxy.rs`: Windows implementation reads/writes WinINet registry values under `HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings`, including ProxyEnable, ProxyServer, ProxyOverride, AutoConfigURL. `set` writes `127.0.0.1:<port>` and a fixed local bypass list, removes PAC temporarily, and backs up prior settings; `restore`, `force_off`, and `recover` restore safely.
- `cores.rs`: `data_dir` is app data plus `core`; `find` searches that directory, the executable directory, executable `core` subdirectory, and resource directory; `version` runs `<core> version`; `download` fetches stable GitHub releases and `extract` writes `.exe`, `.dll`, and `.dat` files using `.part` then rename.

## 5. DNS and routing injection into generated configs

There are **two config builders**: sing-box in `vpn/config.rs` and Xray in `vpn/xray.rs`. A blocklist/allowlist feature must preserve the existing ordering and final routes. In sing-box, append domain DNS rules before the existing bypass-iran rule if the blocklist must take precedence, and append routing rules before the broad final proxy; in Xray, add a `routing.rules` entry before `direct`/other broad entries and add a blackhole outbound if blocking by outbound tag.

### sing-box TUN front (`config.rs:166–219`; exact relevant code)

```rust
pub fn build_tun_front(o: &Opts, socks_port: u16, clash_port: u16, secret: &str, sys_dns: Option<&str>, server_ip: Option<&str>) -> Value {
    let remote = if o.remote_dns.trim().is_empty() { DEFAULT_REMOTE_DNS } else { o.remote_dns.trim() };
    let mut dns_rules = vec![];
    let mut rules = vec![
        json!({ "process_name": ["xray.exe", "xray", "sing-box.exe", "sing-box"], "outbound": "direct" }),
        json!({ "action": "sniff" }),
        json!({ "protocol": "dns", "action": "hijack-dns" }),
        json!({ "ip_is_private": true, "outbound": "direct" }),
    ];
    if o.block_quic {
        rules.push(json!({ "network": "udp", "port": 443, "action": "reject" }));
    }
    if o.bypass_iran {
        dns_rules.push(json!({ "domain_suffix": ir_suffixes(), "server": "dns-local" }));
        rules.push(json!({ "domain_suffix": ir_suffixes(), "outbound": "direct" }));
    }
    json!({
        "log": { "level": "warn", "timestamp": true },
        "dns": {
            "servers": [ dns_server(remote, "dns-remote", true), tun_direct_dns(o, sys_dns), json!({ "type": "udp", "tag": "dns-boot", "server": sys_dns.unwrap_or("8.8.8.8") }) ],
            "rules": dns_rules,
            "final": "dns-remote",
            "strategy": "prefer_ipv4"
        },
```

The remaining TUN object (not repeated here) sets `inbounds` to `tun_inbound(server_ip)`, outbounds to local Xray SOCKS (`tag=proxy`) plus `direct`, and `route` to `{rules, final:"proxy", auto_detect_interface:true, default_domain_resolver:{server:"dns-local",strategy:"prefer_ipv4"}}`.

### sing-box normal config (`config.rs:224–277`; exact relevant code)

```rust
pub fn build(outbound: &Value, o: &Opts, clash_port: u16, secret: &str, log_level: &str, sys_dns: Option<&str>) -> Value {
    // ... local/boot DNS selection above ...
    let mut dns_rules = vec![];
    let mut rules = vec![
        json!({ "action": "sniff" }),
        json!({ "protocol": "dns", "action": "hijack-dns" }),
        json!({ "ip_is_private": true, "outbound": "direct" }),
    ];
    if o.block_quic {
        rules.push(json!({ "network": "udp", "port": 443, "action": "reject" }));
    }
    if o.bypass_iran {
        dns_rules.push(json!({ "domain_suffix": ir_suffixes(), "server": "dns-local" }));
        rules.push(json!({ "domain_suffix": ir_suffixes(), "outbound": "direct" }));
    }
    json!({
        "log": { "level": log_level, "timestamp": true },
        "dns": {
            "servers": [ dns_server(remote, "dns-remote", true), local, boot ],
            "rules": dns_rules,
            "final": "dns-remote",
            "strategy": "prefer_ipv4",
            "cache_capacity": 4096
        },
        "inbounds": inbounds,
        "outbounds": [ prep(outbound, "proxy"), { "type": "direct", "tag": "direct" } ],
        "route": {
            "rules": rules,
            "final": "proxy",
            "auto_detect_interface": true,
            "default_domain_resolver": { "server": "dns-local", "strategy": "prefer_ipv4" }
        },
```

Important keys for a domain blocklist are sing-box `dns.rules` (DNS selection/action) and `route.rules` (traffic action). The current direct allow/bypass rule is `domain_suffix` + `dns-local` / `outbound=direct`; the current default DNS is `dns-remote` and default traffic route is `proxy`.

### Xray config (`xray.rs:407–456`; exact relevant code)

```rust
pub fn build(outbound: &Value, o: &Opts, port: u16, metrics_port: u16, dns: Option<&str>, geo: bool) -> Value {
    let listen = if o.allow_lan { "0.0.0.0" } else { "127.0.0.1" };
    let mut rules = vec![json!({ "type": "field", "ip": PRIVATE, "outboundTag": "direct" })];
    if o.block_quic {
        rules.push(json!({ "type": "field", "network": "udp", "port": "443", "outboundTag": "block" }));
    }
    if o.bypass_iran {
        let mut domains: Vec<String> = vec!["domain:ir".into()];
        domains.extend(IR_DIRECT.iter().map(|d| format!("domain:{d}")));
        if geo {
            domains.push("geosite:category-ir".into());
        }
        rules.push(json!({ "type": "field", "domain": domains, "outboundTag": "direct" }));
        if geo {
            rules.push(json!({ "type": "field", "ip": ["geoip:ir"], "outboundTag": "direct" }));
        }
    }
    let mut outbounds = vec![prep(outbound, "proxy", o.fragment), freedom("direct"), json!({ "protocol": "blackhole", "tag": "block" })];
    // ... optional fragment outbound ...
    let mut dns_servers: Vec<Value> = Vec::new();
    if let Some(ip) = dns {
        dns_servers.push(json!(ip));
    } else if let Some(d) = xray_dns(&o.direct_dns) {
        dns_servers.push(d);
    }
    dns_servers.push(json!("localhost"));
    json!({
        "dns": { "servers": dns_servers, "queryStrategy": "UseIPv4" },
        "outbounds": outbounds,
        "routing": { "domainStrategy": "AsIs", "rules": rules }
    })
}
```

Xray uses `dns.servers`, `routing.rules`, and outbound tags (`direct`, `proxy`, `block`). Xray routing deliberately uses `domainStrategy: "AsIs"` so it does not resolve a domain merely to route it; preserve that when adding geo/blocklist rules. `xray::xray_dns` handles `direct_dns`; in TUN mode `mod.rs::start_cores` passes pre-TUN `system_dns()` as the `dns` argument.

## 6. Persistence and backup/restore

Rust does **not** persist user VPN profiles or `Opts`; those are supplied by JS. No Rust settings/config database or profile backup command exists.

- `cores::data_dir` (`vpn/cores.rs:52`) resolves `app.path().app_data_dir()?.join("core")`, creates it, and is used for downloaded core binaries/assets, generated `xray.json`, `tun.json`, `config.json`, and temporary `test.json`/`xtest.json`. Generated config files are written by `vpn/mod.rs::write_cfg`; delay-test files are removed after tests. `vpn_open_core_dir` opens this directory.
- `sysproxy::init` sets backup path to `<app_data_dir>/core/sysproxy-backup.json`. `Prev` (`sysproxy.rs:13`) persists `enable`, `server`, `overrides`, `ours`, and optional `pac`; it is serde JSON but internal only. `sysproxy::set` writes it before changing WinINet, `restore` reads/removes it, `recover` restores it at startup, and `force_off` uses it for the emergency path.
- `tray::first_hide_hint` uses `<app_data_dir>/tray-hint.done` as a one-byte marker to avoid repeating the tray notification.
- Backup/restore commands: there is no general config backup/restore command. `vpn_restore_proxy` (`vpn/mod.rs:1275`) calls `sysproxy::force_off`; normal disconnect calls `sysproxy::restore`; startup `vpn::init` calls `sysproxy::recover`. `vpn_proxy_info` reports current proxy text. `vpn_kill_leftovers` only kills stale core processes; it does not restore user config.
- On app exit `lib.rs` calls `vpn::shutdown` synchronously; it kills tracked/test core PIDs and restores the proxy if `sysproxy::is_on()`.

## 7. Tray

`src-tauri/src/tray.rs`:

- Uses embedded `icons/tray/off.rgba`, `busy.rgba`, `on.rgba`; `Vpn::{Off,Busy,On}` maps to blue/yellow/red icon bytes (per module comment).
- `init` first builds a hidden custom popup window with `WebviewUrl::App("tray.html".into())`, label `traymenu`, logical size `320x520`, transparent, frameless, always-on-top, not in taskbar. It then creates tray ID `py-tray` with left-click => `show_main`; right-click => `open_menu` at cursor position.
- `open_menu` positions/clamps the popup to the monitor, shows/focuses it, and emits `traymenu://open` to `traymenu`. Focus loss and close are intercepted by `on_window_event` and hide the popup. Main-window close/Alt+F4 is prevented and hides main instead of quitting.
- `first_hide_hint` reads/writes `app_data_dir/tray-hint.done` and sends one notification (`notify`) explaining that the app moved to the tray.
- Registered command `tray_action(app, action)` handles `show`, `hide`, `toggle`, `quit`, and `goto:<tab>`. `toggle` emits `tray://toggle` to `main`; `goto:` shows main and emits `tray://goto` to `main`; `quit` calls `app.exit(0)`.
- `set` updates the OS tray icon/tooltip, truncates the Windows tooltip to 120 characters, and emits `tray://vpn` to `traymenu` with `{state:"off"|"busy"|"on",tip}`. VPN state code calls this on connecting, verified connected, failure, disconnect, and crash.
- `notify` uses `tauri_plugin_notification` for Windows toast notifications.
- `ui/tray.html` invokes `tray_action`; listens to `traymenu://open` and `tray://vpn`; sends main-window events such as `tray://select`, `tray://mode`, `tray://test`, and `tray://best` through the frontend helper. The Rust side only directly emits `traymenu://open`, `tray://vpn`, `tray://toggle`, and `tray://goto`.

## 8. Cargo dependencies and availability

From `src-tauri/Cargo.toml`:

| Dependency | Version | Features / relevant configuration |
|---|---:|---|
| `tauri` | `2` | `tray-icon` |
| `tauri-plugin-opener` | `2` | none specified |
| `tauri-plugin-notification` | `2` | none specified |
| `serde` | `1` | `derive` |
| `serde_json` | `1` | none |
| `tokio` | `1` | `net`, `time`, `sync`, `macros`, `rt-multi-thread`, `process`, `io-util` |
| `reqwest` | `0.12` | `default-features = false`; `rustls-tls`, `stream`, `json` |
| `futures-util` | `0.3` | none |
| `hickory-resolver` | `0.24` | none |
| `if-addrs` | `0.13` | none |
| `bytes` | `1` | none |
| `base64` | `0.22` | none |
| `zip` | `2` | `default-features = false`; `deflate` |

Build dependency: `tauri-build = { version = "2", features = [] }`.

Availability for the proposed blocklist/geo feature:

- **HTTP client: yes.** `reqwest 0.12` is already used throughout (`probe`, subscriptions, GitHub core downloads, geo providers), with rustls TLS, streaming, and JSON.
- **DNS resolver: yes.** `hickory-resolver 0.24` is used for system resolver configuration and explicit DNS benchmarking; Tokio `lookup_host` is also used for ordinary resolution.
- **Regex crate: no.** There is no `regex` dependency. Current code uses string methods and hand-written parsers.

## 9. Existing country/geo detection

All existing public-IP/country/ASN logic is in `src-tauri/src/netinfo.rs`:

- `provider` queries `ip-api`, `ipwho.is`, `ipinfo`, `ipapi.co`, `ifconfig.co`, and `ipify`; extracts IP, country/country code, region, city, timezone, ISP/org/ASN and proxy/hosting/mobile where available.
- `geo_all` queries `ip-api` and `ipwho.is` in parallel first; only if both fail, queries four backups. It chooses the majority IP, merges matching answers, and calls `classify`.
- `classify` normalizes ASN and classifies known Iranian operator ASNs as `iran-isp` or `iran-dc`; known hosting/CDN ASNs as `datacenter` or `cdn`; hosting=true fallback as `datacenter`; otherwise `isp`. It also fills `operator_fa`, `mobile`, `org`, and `hosting`.
- Iranian operator table (`iran_asn`) exact entries: 44244 Irancell; 197207 MCI; 57218 Rightel; 58224 TCI; 12880 DCI/ITC; 48159/49666 TIC; 31549 Shatel; 16322 Pars Online; 43754 Asiatech; 49100/205647/34918 Pishgaman; 25184 Afranet; 42337 Respina; 24631/41881 Fanava; 39501 Sabanet; 50810/51074 Mobinnet; 56402 HiWeb; 44889 Faraboom; 58085/202468/205585/43211 ArvanCloud; 62442 Sahan; 57563 Irancell TD-LTE; 64422 Simay Rayaneh; 39308 Adsel.
- Datacenter/CDN table includes Cloudflare (13335, 209242), Hetzner (24940, 213230), OVH (16276), DigitalOcean (14061), Contabo (51167), Vultr (20473), Linode/Akamai (63949), AWS (16509,14618), Google Cloud (15169,396982), Azure (8075), Oracle (31898), M247 (9009), Leaseweb (60781,28753), Aeza (210644), Datacamp (60068,212238), Hostinger (47583), G-Core (199524,202422), BuyVM (53667), Clouvider (62240), Stark (44477), Flokinet (200651), Regxa (215311), QuadraNet (8100), ColoCrossing (36352), Multacom (35916), Latitude.sh (396356), GIS (207713), WorldStream (49981), Pfcloud (51396), NordVPN (136787), Proton (212513), and Surfshark (209854).
- `network_info` also gets Cloudflare trace (`/cdn-cgi/trace`) for public IPv4/IPv6 and location/colo, compares trace and geo IP, optionally re-queries geo for a differing trace IP, and gathers a separate `direct` geo result through a `no_proxy` client.
- VPN-adjacent routing geo logic is separate: `vpn/xray.rs::build` adds `geosite:category-ir` and `geoip:ir` only when Xray `geoip.dat` and `geosite.dat` exist beside the Xray executable; `config.rs` uses `.ir` and the hard-coded `IR_DIRECT` suffix list. This is routing, not country detection.

## 10. Existing Rust tests

There are **24 `#[test]` functions** in eight test modules (all unit tests; no integration tests were found):

- `gameping.rs`: `methods`.
- `netinfo.rs`: `asn_parse`.
- `sys.rs`: `versions`.
- `stats.rs`: `stats_math`, `median_even`, `ip_classes`.
- `vpn/mod.rs`: `helpers`.
- `vpn/config.rs`: `shape`, `dns_forms`, `iran_bypass_list`, `domain_server_prefers_v4`.
- `vpn/link.rs`: `vless_reality`, `vless_ws_early_data`, `vmess_json`, `ss_formats`, `hy2_ports`, `trojan_tuic_errors`, `alpn_fixups`, `subscription_text`.
- `vpn/xray.rs`: `vless_reality_vision`, `xhttp_and_ws`, `insecure_goes_to_singbox`, `pin_ip`, `fragment_only_tls_and_dns`.

`#[cfg(test)]` modules are at `netinfo.rs:971`, `sys.rs:261`, `gameping.rs:301`, `vpn/mod.rs:1310`, `vpn/link.rs:640`, `vpn/xray.rs:480`, `stats.rs:80`, and `vpn/config.rs:285`.

## 11. Risk list for redesign/refactor

1. **Command registration drift:** every command must remain both attribute-annotated and in `lib.rs::generate_handler!`; either omission breaks JS invocation.
2. **Serde/camelCase contract:** many JS fields are renamed (`remoteDns`, `localPort`, `delayMs`, `countryCode`, etc.). Changing `rename_all`, field names, or `#[serde(skip)]` on `Profile` is a breaking UI/API change.
3. **VPN state lifetime/races:** `state.run` owns stop/done channels and auxiliary tasks; replacing it without the existing stop/wait/abort order can leave cores, stats loops, or proxy settings alive.
4. **Verified-connect semantics:** `vpn_connect` must not report connected before `verify` and, for TUN, `verify_system`; removing either recreates the documented “connected but nothing loads” failure.
5. **TUN DNS loop avoidance:** `system_dns` is captured before TUN, Xray server domains are pre-resolved/pinned, and sing-box uses `dns-local`/`dns-boot`. Changing order or resolver tags can loop DNS through the tunnel and prevent the server connection.
6. **Routing ordering and default behavior:** broad `final=proxy`, private/direct, Iran bypass, QUIC reject, and block rules are order-sensitive. A new ad/tracker blocklist must be inserted with explicit precedence and preserve direct allowlists.
7. **Xray vs sing-box protocol split:** XHTTP, REALITY details, insecure TLS fallback, Hysteria2/TUIC, and transport-specific ALPN handling are intentionally divided between parsers/cores. Refactoring to one generic outbound representation can silently select the wrong core.
8. **Server-IP pinning and SNI preservation:** `pin_server_ip` changes the dial address but deliberately keeps TLS SNI, WS/HTTPUpgrade host, XHTTP host, or gRPC authority. Losing those fields breaks CDN/REALITY links.
9. **Proxy backup safety:** `sysproxy::restore` only overwrites settings while the registry still points at this app's saved `ours` value; changing that guard can overwrite a user's later proxy choice. PAC is separately removed/restored.
10. **Crash cleanup:** `CORE_PIDS`, test PIDs, `kill_leftovers`, `shutdown`, `recover`, and `tray-hint.done` are startup/exit side effects. Process matching is intentionally limited to binaries under the app's core directory.
11. **Metrics shape:** Xray counters are cumulative `stats.outbound.proxy` values while sing-box emits deltas from NDJSON; replacing one with the other will double-count or reset totals.
12. **Delay tests mutate shared core directory:** `test.json` and `xtest.json` are throw-away files and test PIDs are tracked separately. Parallel connect/test operations are guarded by `VpnState.test` but a refactor must retain this exclusion.
13. **HTTP/proxy behavior:** the normal `reqwest` client honors system proxy; local-core clients use `.no_proxy()`; speed-test proxy discovery has its own Windows registry path. Unifying clients can create proxy recursion.
14. **Cross-platform proxy semantics:** automatic system proxy is implemented only on Windows; non-Windows `sysproxy::write` returns an error. TUN admin checks and process cleanup also differ by platform.
15. **Geo classification is heuristic:** country/ASN results come from external services and majority-IP merging, while Iranian operator/datacenter maps are hard-coded. A redesign must not treat missing/contradictory geo as authoritative.
16. **Tray window contract:** `tray.html`, label `traymenu`, exact popup size, focus-loss hiding, and event names are coupled. Changing the label, URL, or event payload breaks the custom tray UI.
17. **Capabilities/window labels:** `capabilities/default.json` explicitly names `main` and `traymenu`; a new window/label or capability-dependent command requires capability updates.
18. **Core asset location:** Xray sets `XRAY_LOCATION_ASSET` to the executable parent while generated config files live under app-data `core`; moving binaries/configs can disable `geoip.dat`/`geosite.dat` lookup.

## Manifest/config notes

- `tauri.conf.json`: product `PacketYellow`, version `0.5.4`, identifier `com.mehdi.packetyellow`, frontend `../ui`, main window label `main`, and `withGlobalTauri=true`; CSP is null.
- `capabilities/default.json`: windows `main` and `traymenu`; permissions are `core:default`, opener/notification defaults, and minimize/close/start-dragging allowances.
- `build.rs` only calls `tauri_build::build()`.
- `main.rs` calls `packetyellow_lib::run()` and sets Windows release subsystem behavior.

## Final counts

- Tauri commands: **37** (37 attributed, 37 registered, mismatch 0).
- Rust-emitted event names: **15 distinct names** (`speed://progress`, `log://entry`, `game://tick`, `monitor://tick`, `vpn://core`, `vpn://step`, `vpn://state`, `vpn://warn`, `vpn://check`, `vpn://stats`, `vpn://delay`, `traymenu://open`, `tray://toggle`, `tray://goto`, `tray://vpn`).
- Serde structs crossing JS boundary: **36**; serde enums crossing boundary: **0**. Internal serde-only disk struct: `Prev` (1).
- Rust unit tests: **24**.

**Event-count note:** 15 distinct Rust event names are listed above; several (`vpn://stats`, `vpn://delay`, and `monitor://tick`) have multiple emission call sites but count once by event name.
