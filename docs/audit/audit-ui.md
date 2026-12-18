# PacketYellow frontend UI audit (scope-limited)

**Audited scope:** `ui/index.html`, `ui/style.css`, `ui/main.js`, `ui/games.js`, `ui/tray.html`, `package.json`, and `docs/index.html`. The UI is Persian (`lang=fa`, `dir=rtl`). `docs/index.html` is a separate static public marketing/landing site (self-contained CSS/JS, download/FAQ/product explanation); it is not the desktop app panel DOM and is only noted here as requested. `package.json` is private package `packetyellow`, version `0.5.4`, with Tauri 2 CLI scripts (`dev`, `build`, `vendor`) and `@tauri-apps/cli` `^2`.

## 1. Page/panel map of `index.html` (document order)

### App chrome before the pages

1. `#splash` (`div`) — startup splash; PacketYellow mark/name, animated bars, `#spQuip` (“در حال آماده‌سازی هسته‌ی شبکه”).
2. `.app` — root grid (titlebar, body layout, statusbar).
3. `.titlebar` (`header`, `data-tauri-drag-region`) — custom titlebar. `.win` buttons `[data-win="minimize"]` (“کوچک کردن”) and `[data-win="close"]` (“بستن”, leaves app in tray); `.logo` with `#tVer` and hidden `#tChan`; social links/buttons (`[data-open]`) for YouTube, Telegram, GitHub; header network pills `#hdot/#hstat`, `#hisp`, `#hloc`, hidden `#hupd`, `#hvs/#hvsTxt`, hidden `#hvpn`.
4. `.layout` — two-column shell. `.side` (`aside`, vertical `role=tablist`) contains nav groups and live-mini summary. Nav activation is `data-tab` on `.nb` buttons: `dash` → “داشبورد زنده”, `sites` → “تست سایت‌ها”, `games` → “پینگ بازی‌ها”, `speed` → “تست سرعت”, `tunnel` → “VPN و کانفیگ‌ها”, `dns` → “تست DNS”, `net` → “اطلاعات شبکه”, `guide` → “راهنما”, `logs` → “لاگ”, `settings` → “تنظیمات”. Group labels are “پایش”, “اتصال”, “کمک”. The live-mini sidebar contains `#mPing`, `#mMode` (TCP/HTTP), `#spark`, `#mJit`, `#mLoss`.
5. `main` — scrollable page host; all page sections below are `.tab` and are hidden except `.tab.on`.

### Page sections in exact document order

1. `#tab-dash` (`section.tab`) — **داشبورد زنده**, activated by `[data-tab="dash"]`. Header mode segmented control `#modeSeg` (auto/TCP/HTTP), `#monToggle`; hidden/conditional `#vpnHint` and `#vpnHintBtn`; telemetry readout `#dNow`, `#dAvg`, `#dMed`, `#dJit`, `#dLoss`, `#dMM`, verdict `#vTitle/#vSub`; chart panel `#chart/#chartAxis/#chartScale/#chartTarget`; latest samples `#log`; target buttons container `#targets`; custom target input `#tgtIn` and `#tgtAdd`; `#modeNote` explains active method.
2. `#tab-sites` — **تست سایت‌ها**, activated by `[data-tab="sites"]`. Add field `#siteIn/#siteAdd`, quick chips `#siteQuick`, summary/tools `#siteSum/#siteClear/#siteRun`, results table body `#siteRows`.
3. `#tab-games` — **پینگ بازی‌ها**, activated by `[data-tab="games"]`. Catalog/search panel `#gSearch`, hero, categories `#gCats`, count/select-all/none `#gCount/#gAll/#gNone`, list `#glist`, custom-game button `#gcNew`; profile panel `#gProfile` (hidden) with `#gpClose`, `#gpIcon/#gpName/#gpCat`, stats `#gpRegions/#gpStatus/#gpPing`, region chips `#gpRegionsList`, actions `#gpSelect/#gpLive`; live monitor panel `#gLive` (hidden) with `#glDot/#glName/#glMeta`, interval `#glInt`, `#glPause/#glClose`, chart `#glChart/#glAxis`, cards `#glCards`; result summary/run `#gSum/#gRun` and table body `#gRows`.
4. `#tab-speed` — **تست سرعت**, activated by `[data-tab="speed"]`. Phase/route/budget/run controls `#spPhase/#spRoute/#spBudget/#spRun`, note `#spNote`; download/upload cards `#spD/#spU`, values `#spDv/#spUv`, tracks `#spDt/#spUt`; metrics `#spLat/#spLoad/#spJit/#spColo/#spData/#spGrade`; hidden error hint `#spErr`; history table `#spHist`.
5. `#tab-tunnel` (`section.tab.vtab`) — **VPN و کانفیگ‌ها**, activated by `[data-tab="tunnel"]`. Header beta badge. Hidden core-missing hint `#vCoreMiss/#coreDl`; connection hero `#vConn` (state/step data attributes) with orb/button `#vBtn/#vBurst`, status/name/meta/quip `#vKick/#vState/#vName/#vMeta/#vQuip`, mode control `#vMode/#vModeNote`, route `#vRoute/#vRouteMid/#vRouteEnd`, steps `#vSteps`, stats `#vStats/#vDown/#vUp/#vDelay/#vTime`, canvas chart `#vChartWrap/#vChart/#vPeak/#vTot`, local address row `#vAddr/#vAddrTxt/#vAddrCopy/#vAddrHow`, quota `#vQuota`; error hint `#vErr/#vErrAdmin`. Config import/drop area `#vDrop/#vIn/#vAdd`; subscription groups `#vGroups`; hidden search wrapper/input `#vFindWrap/#vFind`; tools `#vSum/#vReal/#vBest`, menu `#vPrune/#vClear`; progress `#vProg/#vProgBar/#vProgTxt`; list `#vRows`; details drawer/panel `#vDetail`; advanced `<details class="gd vadv">` controls `#vAutoRe/#vAutoOn/#vBypass/#vQuic/#vFrag/#vLan`, `#vPort/#vDns/#vDDns`, datalists `#vDnsList/#vDDnsList`, core status/actions `#coreInfo/#coreUp/#coreDir/#vReset`.
6. `#tab-dns` — **تست DNS**, activated by `[data-tab="dns"]`. Benchmark `#dnsRun`; add name/IP fields `#dnsName/#dnsIp/#dnsAdd`; table body `#dnsRows`.
7. `#tab-net` — **اطلاعات شبکه**, activated by `[data-tab="net"]`. Refresh/diagnose `#netRefresh/#netDiagnose`; hidden repair center `#netOps/#netOpsText/#netFix`; hidden/status banner `#netBanner`; notes `#netNotes`; generated network cards `#netGrid`; interfaces body `#ifRows`.
8. `#tab-guide` — **راهنما**, activated by `[data-tab="guide"]`. External site/bug/Telegram/YouTube buttons (`data-open`), `#replayOnb`; legend; multiple `<details class="gd">` help sections covering dashboard, sites/status meanings, games, VPN/configs, custom game/live monitoring, speed, DNS, VPN/operator behavior, logs, shortcuts.
9. `#tab-logs` — **لاگ**, activated by `[data-tab="logs"]`. `#logCopy/#logSave/#logClear`; level segmented control `#logLvl` (`data-l=all/error/warn/info`), search `#logQ`, follow checkbox `#logFollow`, count `#logCount`, rendered view `#logView`.
10. `#tab-settings` — **تنظیمات**, activated by `[data-tab="settings"]`. Health header `#setHealth`; quick focus buttons (`data-set-focus="general|vpn|data"`); About card (version IDs `#setVer/#setChan/#setVer2/#setLatest/#setOs/#setAdmin/#setCores`, update `#setUpd`, external links/social cards); `#set-general` card (start select `#setStart`, mode `#setMode`, auto-update `#setAutoUpd`, onboarding `#setOnb`); `#set-vpn` card (`#setProxy`, `#setAdminBtn`, `#setFixProxy`, `#setKill`, VPN goto); `#set-data` card (`#setExport`, file `#setImport`, `#setReset`).

### App chrome after pages and overlays

11. `.statusbar` footer — `#sbPing`, `#sbIp`, `#sbMode`, `#sbVer`, `#sbClock`.
12. `#onb.onb` hidden dialog (`role=dialog`, `aria-modal=true`) — onboarding overlay: `#onbArt`, `#onbStep`, `#onbTitle`, `#onbText`, `#onbExtra`, `#onbDots`, `#onbSkip/#onbPrev/#onbNext`.
13. `#gModal.modal` hidden dialog (`role=dialog`, `aria-modal=true`) — custom game editor. Header `#gmTitle`, tutorial toggle `#gmTutBtn`; tutorial drawer/content `#gmTut` with generated steps; inputs `#gmName`, presets `#gmPresets`, dynamic server rows `#gmServers`, row-add/test `#gmAddSrv/#gmTestAll`; footer `#gmDel/#gmSave/#gmLive`; close `#gmClose`.
14. `#toast` status toast (`role=status`) with icon and generated `<span>` message.

## 2. Exhaustive element-ID contract

The following appendix is generated by `extract_contract.py` (regex extraction from both HTML files and all JS/inline-script sources, not visual inspection). It includes source-generated IDs such as `${p.id}` and tray-only SVG IDs. The selector prefix `tab-` is a dynamic `#tab-` + tab-name query, not a missing concrete element.

HTML IDS (302)
${p.id}
big
card
chart
chartAxis
chartScale
chartTarget
chips
coreDir
coreDl
coreInfo
coreUp
cv
dAvg
dJit
dLoss
dMM
dMed
dNow
dn
dnsAdd
dnsIp
dnsName
dnsRows
dnsRun
dur
err
errTxt
gAll
gCats
gCount
gIntro
gLive
gModal
gNone
gProfile
gRows
gRun
gSearch
gSum
gcNew
glAxis
glCards
glChart
glClose
glDot
glInt
glMeta
glName
glPause
glist
gmAddSrv
gmClose
gmDel
gmLive
gmName
gmPresets
gmSave
gmServers
gmTestAll
gmTitle
gmTut
gmTutBtn
go
goIc
goTxt
gpCat
gpClose
gpIcon
gpLive
gpName
gpPing
gpRegions
gpRegionsList
gpSelect
gpStatus
graph
hdot
hisp
hloc
hstat
hupd
hvpn
hvs
hvsTxt
i-activity
i-alert
i-check
i-chev
i-clock
i-copy
i-db
i-down
i-game
i-gauge
i-globe
i-info
i-list
i-loader
i-logout
i-power
i-scroll
i-shield
i-shield-check
i-trophy
i-up
i-window
i-x
i-zap
ifRows
info
list
log
logBadge
logClear
logCopy
logCount
logFollow
logLvl
logQ
logSave
logView
mJit
mLoss
mMode
mPing
modeNote
modeSeg
monToggle
netBanner
netDiagnose
netFix
netGrid
netNotes
netOps
netOpsText
netRefresh
onb
onbArt
onbDots
onbExtra
onbNext
onbPrev
onbSkip
onbStep
onbText
onbTitle
pick
pickDl
pickNm
quit
quitK
quitTxt
replayOnb
ringIc
sbClock
sbIp
sbMode
sbPing
sbVer
seg
set-data
set-general
set-vpn
setAdmin
setAdminBtn
setAutoUpd
setChan
setCores
setExport
setFixProxy
setHealth
setImport
setKill
setLatest
setMode
setOnb
setOs
setProxy
setReset
setStart
setUpd
setVer
setVer2
shCount
shFind
shTest
sheet
siteAdd
siteClear
siteIn
siteQuick
siteRows
siteRun
siteSum
spBudget
spColo
spD
spData
spDt
spDv
spErr
spGrade
spHist
spJit
spLat
spLoad
spNote
spPhase
spQuip
spRoute
spRun
spU
spUt
spUv
spark
splash
sub
tChan
tVer
tab-dash
tab-dns
tab-games
tab-guide
tab-logs
tab-net
tab-settings
tab-sites
tab-speed
tab-tunnel
targets
tgtAdd
tgtIn
toast
tot
ttl
up
vAdd
vAddr
vAddrCopy
vAddrHow
vAddrTxt
vAutoOn
vAutoRe
vBest
vBtn
vBurst
vBypass
vChart
vChartWrap
vClear
vConn
vCoreMiss
vDDns
vDDnsList
vDelay
vDetail
vDns
vDnsList
vDown
vDrop
vErr
vErrAdmin
vFind
vFindWrap
vFrag
vGroups
vIn
vKick
vLan
vMeta
vMode
vModeNote
vName
vPeak
vPort
vProg
vProgBar
vProgTxt
vPrune
vQuic
vQuip
vQuota
vReal
vReset
vRoute
vRouteEnd
vRouteMid
vRows
vSideDot
vState
vStats
vSteps
vSub
vSum
vTime
vTitle
vTot
vUp
ver
vpnHint
vpnHintBtn

JS REFS (257)
big
card
chart
chartAxis
chartScale
chartTarget
chips
coreDir
coreDl
coreInfo
coreUp
cv
dAvg
dJit
dLoss
dMM
dMed
dNow
dn
dnsAdd
dnsIp
dnsName
dnsRows
dnsRun
dur
err
errTxt
gAll
gCats
gCount
gLive
gModal
gNone
gProfile
gRows
gRun
gSearch
gSum
gcNew
glAxis
glCards
glChart
glClose
glDot
glInt
glMeta
glName
glPause
glist
gmAddSrv
gmClose
gmDel
gmLive
gmName
gmPresets
gmSave
gmServers
gmTestAll
gmTitle
gmTut
gmTutBtn
go
goIc
goTxt
gpCat
gpClose
gpIcon
gpLive
gpName
gpPing
gpRegions
gpRegionsList
gpSelect
gpStatus
graph
hdot
hisp
hloc
hstat
hupd
hvpn
hvs
hvsTxt
ifRows
info
list
log
logBadge
logClear
logCopy
logCount
logFollow
logLvl
logQ
logSave
logView
mJit
mLoss
mMode
mPing
modeNote
modeSeg
monToggle
netBanner
netDiagnose
netFix
netGrid
netNotes
netOps
netOpsText
netRefresh
onb
onbArt
onbDots
onbExtra
onbNext
onbPrev
onbSkip
onbStep
onbText
onbTitle
pick
pickDl
pickNm
quit
quitK
quitTxt
replayOnb
ringIc
sbClock
sbIp
sbMode
sbPing
sbVer
seg
setAdmin
setAdminBtn
setAutoUpd
setCores
setExport
setFixProxy
setImport
setKill
setLatest
setMode
setOnb
setOs
setProxy
setReset
setStart
setUpd
setVer
setVer2
shCount
shFind
shTest
sheet
siteAdd
siteClear
siteIn
siteQuick
siteRows
siteRun
siteSum
spBudget
spColo
spD
spData
spDt
spDv
spErr
spGrade
spHist
spJit
spLat
spLoad
spPhase
spQuip
spRoute
spRun
spU
spUt
spUv
spark
splash
sub
tVer
tab-
targets
tgtAdd
tgtIn
toast
tot
ttl
up
vAdd
vAddr
vAddrCopy
vAddrHow
vAddrTxt
vAutoOn
vAutoRe
vBest
vBtn
vBurst
vBypass
vChart
vChartWrap
vClear
vConn
vCoreMiss
vDDns
vDelay
vDetail
vDns
vDown
vDrop
vErr
vErrAdmin
vFind
vFindWrap
vFrag
vGroups
vIn
vKick
vLan
vMeta
vMode
vModeNote
vName
vPeak
vPort
vProg
vProgBar
vProgTxt
vPrune
vQuic
vQuip
vQuota
vReal
vReset
vRouteEnd
vRouteMid
vRows
vSideDot
vState
vStats
vSteps
vSub
vSum
vTime
vTitle
vTot
vUp
ver
vpnHint
vpnHintBtn

INTERSECTION (256)
big
card
chart
chartAxis
chartScale
chartTarget
chips
coreDir
coreDl
coreInfo
coreUp
cv
dAvg
dJit
dLoss
dMM
dMed
dNow
dn
dnsAdd
dnsIp
dnsName
dnsRows
dnsRun
dur
err
errTxt
gAll
gCats
gCount
gLive
gModal
gNone
gProfile
gRows
gRun
gSearch
gSum
gcNew
glAxis
glCards
glChart
glClose
glDot
glInt
glMeta
glName
glPause
glist
gmAddSrv
gmClose
gmDel
gmLive
gmName
gmPresets
gmSave
gmServers
gmTestAll
gmTitle
gmTut
gmTutBtn
go
goIc
goTxt
gpCat
gpClose
gpIcon
gpLive
gpName
gpPing
gpRegions
gpRegionsList
gpSelect
gpStatus
graph
hdot
hisp
hloc
hstat
hupd
hvpn
hvs
hvsTxt
ifRows
info
list
log
logBadge
logClear
logCopy
logCount
logFollow
logLvl
logQ
logSave
logView
mJit
mLoss
mMode
mPing
modeNote
modeSeg
monToggle
netBanner
netDiagnose
netFix
netGrid
netNotes
netOps
netOpsText
netRefresh
onb
onbArt
onbDots
onbExtra
onbNext
onbPrev
onbSkip
onbStep
onbText
onbTitle
pick
pickDl
pickNm
quit
quitK
quitTxt
replayOnb
ringIc
sbClock
sbIp
sbMode
sbPing
sbVer
seg
setAdmin
setAdminBtn
setAutoUpd
setCores
setExport
setFixProxy
setImport
setKill
setLatest
setMode
setOnb
setOs
setProxy
setReset
setStart
setUpd
setVer
setVer2
shCount
shFind
shTest
sheet
siteAdd
siteClear
siteIn
siteQuick
siteRows
siteRun
siteSum
spBudget
spColo
spD
spData
spDt
spDv
spErr
spGrade
spHist
spJit
spLat
spLoad
spPhase
spQuip
spRoute
spRun
spU
spUt
spUv
spark
splash
sub
tVer
targets
tgtAdd
tgtIn
toast
tot
ttl
up
vAdd
vAddr
vAddrCopy
vAddrHow
vAddrTxt
vAutoOn
vAutoRe
vBest
vBtn
vBurst
vBypass
vChart
vChartWrap
vClear
vConn
vCoreMiss
vDDns
vDelay
vDetail
vDns
vDown
vDrop
vErr
vErrAdmin
vFind
vFindWrap
vFrag
vGroups
vIn
vKick
vLan
vMeta
vMode
vModeNote
vName
vPeak
vPort
vProg
vProgBar
vProgTxt
vPrune
vQuic
vQuip
vQuota
vReal
vReset
vRouteEnd
vRouteMid
vRows
vSideDot
vState
vStats
vSteps
vSub
vSum
vTime
vTitle
vTot
vUp
ver
vpnHint
vpnHintBtn

JS REFERENCED BUT MISSING (1)
tab-

HTML ONLY (46)
${p.id}
gIntro
i-activity
i-alert
i-check
i-chev
i-clock
i-copy
i-db
i-down
i-game
i-gauge
i-globe
i-info
i-list
i-loader
i-logout
i-power
i-scroll
i-shield
i-shield-check
i-trophy
i-up
i-window
i-x
i-zap
set-data
set-general
set-vpn
setChan
setHealth
spNote
tChan
tab-dash
tab-dns
tab-games
tab-guide
tab-logs
tab-net
tab-settings
tab-sites
tab-speed
tab-tunnel
vDDnsList
vDnsList
vRoute

JS reference occurrences
toast:main.js 74 $('toast')
tab-:main.js 116 querySelectorAll('#tab-
onb:main.js 128 $('onb')
gModal:main.js 130 $('gModal')
targets:main.js 174 $('targets')
targets:main.js 175 $('targets')
modeSeg:main.js 179 $('modeSeg')
mMode:main.js 183 $('mMode')
mMode:main.js 184 $('mMode')
modeNote:main.js 186 $('modeNote')
vpnHint:main.js 187 $('vpnHint')
modeSeg:main.js 203 $('modeSeg')
vpnHintBtn:main.js 204 $('vpnHintBtn')
tgtAdd:main.js 205 $('tgtAdd')
tgtIn:main.js 206 $('tgtIn')
tgtIn:main.js 207 $('tgtIn')
tgtAdd:main.js 209 $('tgtAdd')
tgtIn:main.js 209 $('tgtIn')
chart:main.js 235 $('chart')
chartAxis:main.js 235 $('chartAxis')
log:main.js 235 $('log')
spark:main.js 236 $('spark')
vSub:main.js 237 $('vSub')
vTitle:main.js 237 $('vTitle')
vTitle:main.js 237 $('vTitle')
mPing:main.js 242 $('mPing')
mPing:main.js 242 $('mPing')
mJit:main.js 243 $('mJit')
mLoss:main.js 243 $('mLoss')
sbPing:main.js 244 $('sbPing')
spark:main.js 246 $('spark')
dNow:main.js 249 $('dNow')
dNow:main.js 249 $('dNow')
dNow:main.js 250 $('dNow')
dNow:main.js 250 $('dNow')
dNow:main.js 250 $('dNow')
dAvg:main.js 251 $('dAvg')
dJit:main.js 251 $('dJit')
dMed:main.js 251 $('dMed')
dLoss:main.js 252 $('dLoss')
dLoss:main.js 252 $('dLoss')
dMM:main.js 253 $('dMM')
vSub:main.js 254 $('vSub')
vTitle:main.js 254 $('vTitle')
vTitle:main.js 254 $('vTitle')
chartScale:main.js 257 $('chartScale')
chart:main.js 265 $('chart')
chartAxis:main.js 265 $('chartAxis')
log:main.js 266 $('log')
hdot:main.js 272 $('hdot')
hstat:main.js 272 $('hstat')
chartTarget:main.js 279 $('chartTarget')
hdot:main.js 285 $('hdot')
hstat:main.js 285 $('hstat')
monToggle:main.js 287 $('monToggle')
monToggle:main.js 289 $('monToggle')
siteQuick:main.js 303 $('siteQuick')
siteQuick:main.js 304 $('siteQuick')
siteSum:main.js 306 $('siteSum')
siteRows:main.js 307 $('siteRows')
siteRows:main.js 322 $('siteRows')
siteIn:main.js 326 $('siteIn')
siteIn:main.js 329 $('siteIn')
siteAdd:main.js 331 $('siteAdd')
siteIn:main.js 331 $('siteIn')
siteClear:main.js 332 $('siteClear')
siteRun:main.js 333 $('siteRun')
gSearch:main.js 352 $('gSearch')
gCats:main.js 357 $('gCats')
gCats:main.js 358 $('gCats')
gCount:main.js 362 $('gCount')
glist:main.js 363 $('glist')
glist:main.js 365 $('glist')
glist:main.js 366 $('glist')
glist:main.js 367 $('glist')
glist:main.js 368 $('glist')
gSum:main.js 371 $('gSum')
gProfile:main.js 375 $('gProfile')
gpName:main.js 376 $('gpName')
gpCat:main.js 378 $('gpCat')
gpIcon:main.js 379 $('gpIcon')
gpIcon:main.js 380 $('gpIcon')
gpRegions:main.js 382 $('gpRegions')
gpStatus:main.js 383 $('gpStatus')
gpPing:main.js 385 $('gpPing')
gpRegionsList:main.js 386 $('gpRegionsList')
gpSelect:main.js 387 $('gpSelect')
gProfile:main.js 390 $('gProfile')
gpClose:main.js 390 $('gpClose')
gpSelect:main.js 391 $('gpSelect')
gpLive:main.js 392 $('gpLive')
gRows:main.js 396 $('gRows')
gRows:main.js 398 $('gRows')
gSearch:main.js 412 $('gSearch')
gAll:main.js 413 $('gAll')
gNone:main.js 414 $('gNone')
gRun:main.js 415 $('gRun')
gRows:main.js 430 $('gRows')
gmTitle:main.js 491 $('gmTitle')
gmName:main.js 492 $('gmName')
gmServers:main.js 493 $('gmServers')
gmServers:main.js 494 $('gmServers')
gmPresets:main.js 495 $('gmPresets')
gmDel:main.js 496 $('gmDel')
gmTut:main.js 497 $('gmTut')
gModal:main.js 499 $('gModal')
gmName:main.js 500 $('gmName')
gModal:main.js 502 $('gModal')
gmName:main.js 504 $('gmName')
gmServers:main.js 509 $('gmServers')
gcNew:main.js 528 $('gcNew')
gmClose:main.js 529 $('gmClose')
gModal:main.js 530 $('gModal')
gModal:main.js 530 $('gModal')
gModal:main.js 531 $('gModal')
gmSave:main.js 531 $('gmSave')
gmAddSrv:main.js 532 $('gmAddSrv')
gmServers:main.js 532 $('gmServers')
gmServers:main.js 532 $('gmServers')
gmServers:main.js 533 $('gmServers')
gmAddSrv:main.js 534 $('gmAddSrv')
gmServers:main.js 534 $('gmServers')
gmServers:main.js 537 $('gmServers')
gmServers:main.js 538 $('gmServers')
gmServers:main.js 539 $('gmServers')
gmTestAll:main.js 539 $('gmTestAll')
gmTut:main.js 540 $('gmTut')
gmTut:main.js 540 $('gmTut')
gmTutBtn:main.js 540 $('gmTutBtn')
gmPresets:main.js 541 $('gmPresets')
gmName:main.js 544 $('gmName')
gmName:main.js 544 $('gmName')
gmServers:main.js 546 $('gmServers')
gmServers:main.js 546 $('gmServers')
gmSave:main.js 555 $('gmSave')
gmLive:main.js 556 $('gmLive')
gmDel:main.js 557 $('gmDel')
gLive:main.js 579 $('gLive')
gLive:main.js 580 $('gLive')
gLive:main.js 595 $('gLive')
glName:main.js 607 $('glName')
glDot:main.js 608 $('glDot')
glMeta:main.js 609 $('glMeta')
glInt:main.js 610 $('glInt')
glPause:main.js 611 $('glPause')
glAxis:main.js 624 $('glAxis')
glChart:main.js 624 $('glChart')
glCards:main.js 626 $('glCards')
glPause:main.js 633 $('glPause')
glClose:main.js 634 $('glClose')
glInt:main.js 635 $('glInt')
spBudget:main.js 648 $('spBudget')
spBudget:main.js 649 $('spBudget')
spHist:main.js 652 $('spHist')
spRun:main.js 657 $('spRun')
spRun:main.js 658 $('spRun')
spErr:main.js 660 $('spErr')
spErr:main.js 660 $('spErr')
spRun:main.js 666 $('spRun')
spPhase:main.js 667 $('spPhase')
spRun:main.js 667 $('spRun')
spD:main.js 671 $('spD')
spErr:main.js 671 $('spErr')
spPhase:main.js 671 $('spPhase')
spPhase:main.js 671 $('spPhase')
spU:main.js 671 $('spU')
spLat:main.js 674 $('spLat')
spPhase:main.js 674 $('spPhase')
spD:main.js 675 $('spD')
spDt:main.js 675 $('spDt')
spDv:main.js 675 $('spDv')
spLoad:main.js 675 $('spLoad')
spPhase:main.js 675 $('spPhase')
spD:main.js 676 $('spD')
spDv:main.js 676 $('spDv')
spPhase:main.js 676 $('spPhase')
spU:main.js 676 $('spU')
spUt:main.js 676 $('spUt')
spUv:main.js 676 $('spUv')
spDv:main.js 678 $('spDv')
spUv:main.js 678 $('spUv')
spJit:main.js 679 $('spJit')
spLat:main.js 679 $('spLat')
spLoad:main.js 679 $('spLoad')
spColo:main.js 680 $('spColo')
spData:main.js 680 $('spData')
spRoute:main.js 681 $('spRoute')
spRoute:main.js 682 $('spRoute')
spGrade:main.js 684 $('spGrade')
spGrade:main.js 684 $('spGrade')
spU:main.js 685 $('spU')
spPhase:main.js 687 $('spPhase')
spDt:main.js 689 $('spDt')
spPhase:main.js 689 $('spPhase')
spUt:main.js 689 $('spUt')
spD:main.js 696 $('spD')
spU:main.js 696 $('spU')
spPhase:main.js 697 $('spPhase')
spPhase:main.js 697 $('spPhase')
spRun:main.js 699 $('spRun')
vQuip:main.js 732 $('vQuip')
vBurst:main.js 737 $('vBurst')
vQuota:main.js 771 $('vQuota')
vQuota:main.js 794 $('vQuota')
hvs:main.js 805 $('hvs')
hvsTxt:main.js 806 $('hvsTxt')
hvpn:main.js 808 $('hvpn')
hvs:main.js 810 $('hvs')
vErr:main.js 821 $('vErr')
vErr:main.js 822 $('vErr')
vErrAdmin:main.js 823 $('vErrAdmin')
vIn:main.js 866 $('vIn')
vGroups:main.js 884 $('vGroups')
vRows:main.js 902 $('vRows')
vSum:main.js 917 $('vSum')
vFindWrap:main.js 918 $('vFindWrap')
vProg:main.js 920 $('vProg')
vProgBar:main.js 921 $('vProgBar')
vProgTxt:main.js 921 $('vProgTxt')
vDetail:main.js 926 $('vDetail')
vDetail:main.js 935 $('vDetail')
vChart:main.js 943 $('vChart')
vPeak:main.js 960 $('vPeak')
vSteps:main.js 976 $('vSteps')
vConn:main.js 990 $('vConn')
vBtn:main.js 992 $('vBtn')
vBtn:main.js 993 $('vBtn')
vState:main.js 995 $('vState')
vKick:main.js 997 $('vKick')
vName:main.js 999 $('vName')
vMeta:main.js 1000 $('vMeta')
vRouteMid:main.js 1008 $('vRouteMid')
vRouteEnd:main.js 1009 $('vRouteEnd')
vModeNote:main.js 1011 $('vModeNote')
vStats:main.js 1012 $('vStats')
vUp:main.js 1013 $('vUp')
vDown:main.js 1014 $('vDown')
vTime:main.js 1015 $('vTime')
vTot:main.js 1016 $('vTot')
vChartWrap:main.js 1017 $('vChartWrap')
vDelay:main.js 1019 $('vDelay')
vDelay:main.js 1020 $('vDelay')
vSideDot:main.js 1021 $('vSideDot')
vAddr:main.js 1023 $('vAddr')
vAddrTxt:main.js 1025 $('vAddrTxt')
vAddrHow:main.js 1026 $('vAddrHow')
vAddrCopy:main.js 1029 $('vAddrCopy')
vErrAdmin:main.js 1030 $('vErrAdmin')
vMode:main.js 1033 $('vMode')
vDDns:main.js 1034 $('vDDns')
vDns:main.js 1034 $('vDns')
vPort:main.js 1034 $('vPort')
vAutoOn:main.js 1035 $('vAutoOn')
vAutoRe:main.js 1035 $('vAutoRe')
vBypass:main.js 1036 $('vBypass')
vFrag:main.js 1036 $('vFrag')
vLan:main.js 1036 $('vLan')
vQuic:main.js 1036 $('vQuic')
coreInfo:main.js 1039 $('coreInfo')
vCoreMiss:main.js 1046 $('vCoreMiss')
coreUp:main.js 1047 $('coreUp')
coreUp:main.js 1048 $('coreUp')
vBtn:main.js 1092 $('vBtn')
vAdd:main.js 1094 $('vAdd')
vIn:main.js 1095 $('vIn')
vDrop:main.js 1100 $('vDrop')
vIn:main.js 1110 $('vIn')
vIn:main.js 1110 $('vIn')
vAdd:main.js 1111 $('vAdd')
vIn:main.js 1111 $('vIn')
vIn:main.js 1111 $('vIn')
vGroups:main.js 1112 $('vGroups')
vRows:main.js 1125 $('vRows')
vAdd:main.js 1126 $('vAdd')
vRows:main.js 1142 $('vRows')
vReal:main.js 1169 $('vReal')
vBest:main.js 1185 $('vBest')
vPrune:main.js 1198 $('vPrune')
vPrune:main.js 1199 $('vPrune')
vClear:main.js 1204 $('vClear')
vClear:main.js 1205 $('vClear')
vMode:main.js 1216 $('vMode')
vPort:main.js 1217 $('vPort')
vPort:main.js 1218 $('vPort')
vBypass:main.js 1229 $('vBypass')
vBypass:main.js 1229 $('vBypass')
vQuic:main.js 1230 $('vQuic')
vQuic:main.js 1230 $('vQuic')
vLan:main.js 1231 $('vLan')
vLan:main.js 1231 $('vLan')
vFrag:main.js 1232 $('vFrag')
vFrag:main.js 1232 $('vFrag')
vAutoRe:main.js 1233 $('vAutoRe')
vAutoRe:main.js 1233 $('vAutoRe')
vAutoOn:main.js 1234 $('vAutoOn')
vAutoOn:main.js 1234 $('vAutoOn')
vFind:main.js 1235 $('vFind')
vFind:main.js 1235 $('vFind')
vReset:main.js 1251 $('vReset')
coreDir:main.js 1252 $('coreDir')
coreDl:main.js 1253 $('coreDl')
coreUp:main.js 1253 $('coreUp')
coreInfo:main.js 1255 $('coreInfo')
vTime:main.js 1301 $('vTime')
dnsRows:main.js 1351 $('dnsRows')
dnsRows:main.js 1361 $('dnsRows')
dnsRows:main.js 1362 $('dnsRows')
dnsAdd:main.js 1365 $('dnsAdd')
dnsIp:main.js 1366 $('dnsIp')
dnsName:main.js 1366 $('dnsName')
dnsIp:main.js 1369 $('dnsIp')
dnsName:main.js 1369 $('dnsName')
dnsAdd:main.js 1371 $('dnsAdd')
dnsIp:main.js 1371 $('dnsIp')
dnsRun:main.js 1372 $('dnsRun')
netBanner:main.js 1388 $('netBanner')
netBanner:main.js 1389 $('netBanner')
netBanner:main.js 1390 $('netBanner')
netNotes:main.js 1393 $('netNotes')
netGrid:main.js 1395 $('netGrid')
netGrid:main.js 1422 $('netGrid')
ifRows:main.js 1423 $('ifRows')
hisp:main.js 1424 $('hisp')
hloc:main.js 1424 $('hloc')
sbIp:main.js 1424 $('sbIp')
hvpn:main.js 1425 $('hvpn')
hisp:main.js 1433 $('hisp')
hloc:main.js 1433 $('hloc')
netGrid:main.js 1433 $('netGrid')
netRefresh:main.js 1453 $('netRefresh')
netDiagnose:main.js 1454 $('netDiagnose')
netOps:main.js 1456 $('netOps')
netOpsText:main.js 1456 $('netOpsText')
netOpsText:main.js 1459 $('netOpsText')
netFix:main.js 1460 $('netFix')
netOps:main.js 1461 $('netOps')
netFix:main.js 1463 $('netFix')
netOpsText:main.js 1463 $('netOpsText')
netFix:main.js 1466 $('netFix')
netOpsText:main.js 1468 $('netOpsText')
netOpsText:main.js 1471 $('netOpsText')
netOpsText:main.js 1473 $('netOpsText')
logBadge:main.js 1481 getElementById('logBadge')
logQ:main.js 1484 $('logQ')
logView:main.js 1489 $('logView')
logCount:main.js 1491 $('logCount')
logFollow:main.js 1494 $('logFollow')
logLvl:main.js 1498 $('logLvl')
logLvl:main.js 1498 $('logLvl')
logLvl:main.js 1499 $('logLvl')
logQ:main.js 1500 $('logQ')
logCopy:main.js 1501 $('logCopy')
logSave:main.js 1502 $('logSave')
logClear:main.js 1508 $('logClear')
onbArt:main.js 1541 $('onbArt')
onbStep:main.js 1542 $('onbStep')
onbText:main.js 1543 $('onbText')
onbTitle:main.js 1543 $('onbTitle')
onbExtra:main.js 1544 $('onbExtra')
onbExtra:main.js 1545 $('onbExtra')
onbDots:main.js 1546 $('onbDots')
onbPrev:main.js 1547 $('onbPrev')
onbNext:main.js 1548 $('onbNext')
onb:main.js 1552 $('onb')
onb:main.js 1552 $('onb')
onbNext:main.js 1552 $('onbNext')
onb:main.js 1553 $('onb')
onb:main.js 1553 $('onb')
onbNext:main.js 1556 $('onbNext')
onbPrev:main.js 1557 $('onbPrev')
onbNext:main.js 1559 $('onbNext')
onbPrev:main.js 1560 $('onbPrev')
onbSkip:main.js 1561 $('onbSkip')
replayOnb:main.js 1562 $('replayOnb')
hupd:main.js 1605 $('hupd')
hupd:main.js 1611 $('hupd')
sbVer:main.js 1630 $('sbVer')
setVer2:main.js 1632 $('setVer2')
setVer2:main.js 1632 $('setVer2')
tVer:main.js 1647 $('tVer')
setVer:main.js 1657 $('setVer')
setVer2:main.js 1657 $('setVer2')
setLatest:main.js 1658 $('setLatest')
setOs:main.js 1664 $('setOs')
setAdmin:main.js 1665 $('setAdmin')
setAdmin:main.js 1666 $('setAdmin')
setAdminBtn:main.js 1667 $('setAdminBtn')
setCores:main.js 1669 $('setCores')
setStart:main.js 1670 $('setStart')
setMode:main.js 1671 $('setMode')
setAutoUpd:main.js 1672 $('setAutoUpd')
setProxy:main.js 1676 $('setProxy')
setProxy:main.js 1677 $('setProxy')
setProxy:main.js 1677 $('setProxy')
setUpd:main.js 1679 $('setUpd')
setStart:main.js 1680 $('setStart')
setStart:main.js 1680 $('setStart')
setMode:main.js 1681 $('setMode')
setAutoUpd:main.js 1682 $('setAutoUpd')
setAutoUpd:main.js 1682 $('setAutoUpd')
setOnb:main.js 1683 $('setOnb')
setAdminBtn:main.js 1684 $('setAdminBtn')
setFixProxy:main.js 1685 $('setFixProxy')
setProxy:main.js 1687 $('setProxy')
setKill:main.js 1690 $('setKill')
setExport:main.js 1695 $('setExport')
setImport:main.js 1704 $('setImport')
setImport:main.js 1705 $('setImport')
setImport:main.js 1705 $('setImport')
setReset:main.js 1713 $('setReset')
setReset:main.js 1714 $('setReset')
spQuip:main.js 1727 $('spQuip')
sbMode:main.js 1730 $('sbMode')
sbClock:main.js 1731 $('sbClock')
splash:main.js 1739 $('splash')
splash:main.js 1739 $('splash')
ringIc:tray.html 296 $('ringIc')
ttl:tray.html 297 $('ttl')
sub:tray.html 298 $('sub')
big:tray.html 301 $('big')
big:tray.html 302 $('big')
chips:tray.html 310 $('chips')
err:tray.html 311 $('err')
errTxt:tray.html 311 $('errTxt')
errTxt:tray.html 311 $('errTxt')
graph:tray.html 313 $('graph')
tot:tray.html 314 $('tot')
dn:tray.html 315 $('dn')
up:tray.html 315 $('up')
info:tray.html 332 $('info')
info:tray.html 332 $('info')
pickNm:tray.html 336 $('pickNm')
pickNm:tray.html 337 $('pickNm')
pickDl:tray.html 338 $('pickDl')
pick:tray.html 339 $('pick')
seg:tray.html 342 $('seg')
goIc:tray.html 344 $('goIc')
goTxt:tray.html 345 $('goTxt')
go:tray.html 346 $('go')
sheet:tray.html 348 $('sheet')
shFind:tray.html 352 $('shFind')
shFind:tray.html 353 $('shFind')
shCount:tray.html 356 $('shCount')
shTest:tray.html 357 $('shTest')
shTest:tray.html 358 $('shTest')
list:tray.html 359 $('list')
sheet:tray.html 363 $('sheet')
sheet:tray.html 363 $('sheet')
shFind:tray.html 364 $('shFind')
shFind:tray.html 364 $('shFind')
shFind:tray.html 364 $('shFind')
quit:tray.html 369 $('quit')
quitTxt:tray.html 370 $('quitTxt')
quitK:tray.html 371 $('quitK')
cv:tray.html 377 $('cv')
toast:tray.html 395 $('toast')
sheet:tray.html 448 $('sheet')
shFind:tray.html 452 $('shFind')
dur:tray.html 457 $('dur')
dur:tray.html 457 $('dur')
ver:tray.html 460 $('ver')
card:tray.html 463 $('card')
dn:tray.html 483 $('dn')
up:tray.html 483 $('up')
tot:tray.html 484 $('tot')

JS queried classes (8)
gm-row
it
nb
onb-body
seg
tab
tgt
vmore

JS queried data attrs (38)
data-a
data-act
data-b
data-c
data-cp
data-del
data-edit
data-f
data-g
data-goto
data-i
data-id
data-l
data-live
data-m
data-n
data-open
data-preset
data-profile
data-qr
data-rm
data-rmsrv
data-rs
data-s
data-set-focus
data-setFocus
data-st
data-state
data-step
data-sure
data-tab
data-testsrv
data-touched
data-u
data-up
data-vd
data-vempty
data-win


## 3. Every Tauri `invoke` command call

There are **42 command call sites** in the audited JS (main + tray, excluding the helper declarations themselves), covering **36 unique command names**. Args shown are literal shapes; “none” means the call passes no second argument.

| Command | Args passed | Source line(s) | UI feature |
|---|---|---|---|
| `ping_many` | `{ targets, count }` (`count` default 6) | `main.js:24`, used at `main.js:431` | Dashboard target sampling and selected-game region ping batch |
| `check_sites` | `{ urls }` | `main.js:25`, used at `main.js:337` | Site test all |
| `dns_benchmark` | `{ resolvers }` | `main.js:26`, used at `main.js:1373` | DNS benchmark |
| `network_info` | none | `main.js:27`, used at `main.js:1432` | Network cards/header/status |
| `network_diagnose` | none | `main.js:28`, used at `main.js:1458` | Network troubleshooting diagnosis |
| `network_repair` | none | `main.js:29`, used at `main.js:1470` | Automatic DNS/proxy/Winsock repair |
| `steam_servers` | none | `main.js:30`, used at `main.js:404` | Resolve live Steam game server regions |
| `speed_cancel` | none | `main.js:31`, used at `main.js:667` | Stop speed test |
| `speed_test` | `{ budgetMb }` | `main.js:34`, used at `main.js:673` | Speed test (progress is separately listened to) |
| `start_monitor` | `{ host, port, url, mode, intervalMs: 1000 }` | `main.js:40` | Start dashboard live monitor |
| `stop_monitor` | none | `main.js:42` | Stop dashboard monitor |
| `game_probe` | `{ host, port: a.port || null, method }` | `main.js:483` | Custom game server one-shot probe |
| `game_live_start` | `{ session, targets: [{id,host,port,method}], intervalMs }` | `main.js:586` | Selected game live ping |
| `game_live_stop` | none | `main.js:594` | Stop game live ping |
| `vpn_fetch_sub` | `{ url: sub.url }` | `main.js:763` | Refresh subscription quota/info; used by add/update subscription at `main.js:842` |
| `vpn_parse` | `{ text: rest }` | `main.js:865` | Parse pasted manual config links |
| `vpn_parse` | `{ text: bare.map(p => p.raw).join('\\n') }` | `main.js:1310` | Backfill details/engine for old saved profiles |
| `vpn_parse` | `{ text: old }` | `main.js:1319` | One-time migration from old `tunnels` storage |
| `vpn_inspect` | `{ raw: p.raw }` | `main.js:939` | Copy core JSON in config details |
| `vpn_check` | none | `main.js:969` | Periodic real tunnel health / delay check |
| `vpn_core_info` | none | `main.js:1053` | Show Xray/sing-box installation status |
| `vpn_connect` | `{ raw: p.raw, opts: vpn.opts }` | `main.js:1064` | Connect selected config |
| `vpn_disconnect` | none | `main.js:1087` | Disconnect tunnel |
| `vpn_delay_test` | `{ links: list.map(p => p.raw) }` | `main.js:1154` | Bulk real-delay test |
| `vpn_open_core_dir` | none | `main.js:1252` | Open core directory |
| `vpn_core_download` | none | `main.js:1256` | Download/update Xray and sing-box cores |
| `log_from_ui` | `{ level, src, msg }` | `main.js:55` via `rawInvoke` | Persist UI-generated errors/warnings into Rust logs |
| `tray_action` | `{ action: 'goto:tunnel' }` | `main.js:1274` | Tell tray to show/open tunnel route when no selection |
| `vpn_status` | none | `main.js:1302`; tray `tray.html:399` | Restore current connection state on startup/poll tray |
| `net_signature` | none | `main.js:1447` via `rawInvoke` | Cheap network/VPN-change fingerprint polling |
| `clear_logs` | none | `main.js:1508` via `rawInvoke` | Clear Rust log store |
| `get_logs` | none | `main.js:1513` via `rawInvoke` | Load historical Rust logs |
| `check_update` | none | `main.js:1577` | Check GitHub update info |
| `app_info` | none | `main.js:1645` | Load OS/arch/admin/version info |
| `app_relaunch_admin` | none | `main.js:1653` | Relaunch elevated for TUN |
| `vpn_proxy_info` | none | `main.js:1677` | Show current Windows proxy setting |
| `vpn_restore_proxy` | none | `main.js:1687` | Turn off/recover leftover Windows proxy |
| `vpn_kill_leftovers` | none | `main.js:1692` | Kill leftover VPN cores |
| `tray_action` | `{ action: a }` | `tray.html:259` (all tray actions) | Tray menu actions: open/hide/toggle/best/test/mode/quit/goto |
| `vpn_status` | none | `tray.html:399`, `tray.html:490` | Tray refresh and busy-state polling |

`main.js:5` (`rawInvoke(cmd,args)`) and `main.js:8` (`invoke(cmd,args)`) are wrappers, not additional command names. `tray.html:257` is the tray wrapper.

## 4. Tauri event listeners

### Main window (`main.js`)

- `speed://progress` — `api.speed`; forwards `payload` to speed progress renderer, then unsubscribes in `finally`.
- `monitor://tick` — `api.startMonitor`; filters by target key (URL in HTTP mode, host otherwise), forwards `rttMs` to dashboard tick handler; unsubscribes on stop/error.
- `game://tick` — `initLive`; accepts matching session while live monitor is running, appends each server RTT/null sample, caps each series at 60, schedules redraw.
- `vpn://core` — core download button; updates `#coreInfo` with core, percentage, MB.
- `vpn://state` — updates `vpn.status`; clears check/traffic on off, displays errors, starts failover on unexpected loss, rerenders and re-polls network.
- `vpn://step` — while connecting, updates step number/text and connection timeline (`#vSteps`).
- `tray://toggle` — tray connect/disconnect; if no selected config, tells tray/show tunnel; otherwise calls connect/disconnect.
- `tray://select` — selects profile from tray; optionally disconnects current and connects requested profile.
- `tray://mode` — validates proxy/TUN/local mode, persists it, reconnects if already connected.
- `tray://best` — asks fastest-config connection, or sends busy error to tray.
- `tray://test` — starts bulk test if no test already running.
- `tray://goto` — switches to a valid tab from tray.
- `vpn://stats` — stores instantaneous/up/down totals, shifts 60-point chart histories, rerenders tunnel if visible.
- `vpn://warn` — shows VPN error and toast that system proxy was not set.
- `vpn://check` — updates tunnel check/IP/location/delay and logs a warning if no delay.
- `vpn://delay` — maps result index to current batch profile, stores real delay/error/time, increments progress and rerenders.
- `log://entry` — `initLogs` adds Rust log payload to UI log list.

### Tray window (`tray.html` inline script)

- `traymenu://open` — resets quit arm, closes sheet, replay-pops card, refreshes status.
- `tray://vpn` — maps Rust tray state `on/busy/off` to tray state/status and redraws.
- `vpn://state` — updates tray status/error and redraws.
- `vpn://check` — updates tray delay/check and redraws.
- `vpn://stats` — updates traffic history, rate labels, totals, graph.
- `tray://error` — shows transient error; resets busy/off if not connected.
- `tray://refresh` — clears tray testing state and redraws.

## 5. Feature checklist (nothing-delete checklist)

### Dashboard / داشبورد زنده
- [ ] Show current/average/median/jitter/loss/min-max telemetry (`drawMonitor`, `stats`, `verdict`).
- [ ] Start/stop/restart 90-sample monitor (`restart`, `api.startMonitor`, `stop_monitor`, `onTick`).
- [ ] Auto/TCP/HTTP measurement mode, automatic VPN-aware mode, mode note and warning (`setMode`, `applyMode`, `setAutoVpn`, `renderMode`).
- [ ] Select built-in targets Cloudflare, Google, Microsoft, Steam, Aparat, Digikala (`TARGETS`, `renderTargets`).
- [ ] Parse/add custom `host:port` or HTTP(S) target and persist it (`parseTarget`, `tgtAdd` handler, `store`).
- [ ] Draw SVG ping chart/axis, sidebar sparkline, latest sample log and verdict (`drawMonitor`, `onTick`).
- [ ] Header/footer ISP/location/IP/mode/status updates (`renderNet`, `renderMode`, `pollNet`).
- [ ] Detect network/VPN changes and switch monitor method (`pollNet`, `loadNet`).

### Site test / تست سایت‌ها
- [ ] Seed and persist quick/custom site list (`QUICK`, `sites`, `saveSites`).
- [ ] Add site by button or Enter, normalize URL (`addSite`).
- [ ] Quick-site chips, remove rows, clear all (`renderSites`, handlers).
- [ ] Test all sites in Rust and map results safely by URL (`api.checkSites`, `siteRun`).
- [ ] Render open/slow/restricted/DNS/SNI/connection/DNS-timeout states and DNS/ping/response/code columns (`renderSites`, `S_LABEL`).

### Game ping / پینگ بازی‌ها
- [ ] Search/filter catalog and categories (all/selected/custom/category) (`visibleGames`, `renderCats`, `renderGList`).
- [ ] Select individual games; select all visible; clear selection; persist selection (`saveSel`, `gAll`, `gNone`).
- [ ] Render catalog avatars, Steam/region counts, custom edit/delete controls (`renderGList`).
- [ ] Open game profile with badge/studio/genre/regions/status/best ping (`openGameProfile`).
- [ ] Select/unselect from profile; close profile; start live monitoring from profile (`gpSelect`, `gpClose`, `gpLive`).
- [ ] Resolve Steam servers and display localized data-center names (`steamServers`, `dcName`).
- [ ] De-duplicate shared game target host/port/method before batch ping; fan results back to games/regions and rank best (`gRun`, `api.pingMany`, `renderGRows`).
- [ ] Show RTT, jitter, loss, method/Fake-IP notes, meters and best-region star (`renderGRows`).
- [ ] Add/edit/delete custom game with name and server tuples (`openGameEditor`, `readGameEditor`, `saveGameEditor`, `gmDel`).
- [ ] Custom server parser and validation (IPv4/hostname/IPv6/optional port) (`parseAddr`, `gmCheckRow`).
- [ ] Presets for CS/Source, SA-MP, Minecraft, FiveM, TF2/GMod, auto; smart port-to-method selection (`GM_PRESETS`, `PORT_METHOD`).
- [ ] Probe one server or all editor rows; methods auto/ICMP/TCP/A2S/SA-MP (`gmTest`, `gmTestAll`, `game_probe`).
- [ ] First-use tutorial in editor, Enter/Escape/modal-backdrop close (`gmTut`, `gmTutBtn`, key handlers).
- [ ] Live monitor up to 12 servers, pause/resume/close, interval 0.5/1/2 s, 60 samples, per-server chart/cards/stats (`startLive`, `liveInvoke`, `stopLive`, `liveStats`, `renderLive`).

### Speed test / تست سرعت
- [ ] Choose 3/10/25 MB budget and persist it (`spBudget`, `renderSpBudget`).
- [ ] Start/cancel speed test with latency/download/upload progress (`api.speed`, `api.speedCancel`, `spRun`).
- [ ] Show proxy/direct route and Cloudflare colo (`spRoute`, speed result handler).
- [ ] Show idle/loaded latency, jitter, data use, bufferbloat grade (`bloatGrade`).
- [ ] Surface warnings/errors and link to logs (`spError`, `spErr`).
- [ ] Persist/render last 15 speed results (`spHist`, `renderSpHist`).

### Network tools / ابزار شبکه
- [ ] DNS benchmark against built-in/system/custom resolvers; show median/min/success/real-vs-filtered response (`DNS_PRESETS`, `dnsList`, `api.dns`, `renderDns`).
- [ ] Add/delete custom DNS including IPv4/IPv6/host:port validation (`validDns`, handlers).
- [ ] Refresh and render public/direct IP, ISP/org/ASN/geo/timezone/colo, VPN/proxy/WARP/CGNAT, local interface/gateway/MAC/MTU/DNS/Wi-Fi (`loadNet`, `renderNet`).
- [ ] Copy IP/gateway/interface values (`copy`, generated `data-cp`).
- [ ] Diagnose DNS/proxy/gateway/route/Winsock and show repairability (`netDiagnose`).
- [ ] Run automatic repair, reload network info (`netFix`, `api.netRepair`).
- [ ] Render interface table and network notes/banner (`renderNet`).

### VPN / VPN و کانفیگ‌ها
- [ ] Import manual VLESS/VMess/Trojan/SS/Hysteria/TUIC/SOCKS links and multi-line input (`vImport`, `vpn_parse`).
- [ ] Import subscriptions, parse/update subscription profiles and metadata/quota (`addSub`, `refreshSubInfo`, `vpn_fetch_sub`).
- [ ] Import by clipboard when textarea is empty, Enter, Ctrl+V anywhere on tunnel tab, drag/drop text/file (`vAdd`, `paste`, `vDrop`).
- [ ] Deduplicate raw links; generate profile IDs; persist profile selection (`addProfiles`, `vid`).
- [ ] Group profiles into all/manual/subscription groups; update/delete subscription (`renderVGroups`, group click handler).
- [ ] Search by name/host/protocol, hide search for short lists (`vFind`, `vMatch`).
- [ ] Render selected/live/config protocol/security/network/latency/error cards (`renderVRows`, `latCell`).
- [ ] Select row, connect icon, double-click connect, prevent deleting live config (`vRows` handlers).
- [ ] Connect/disconnect through real tunnel verification and animated steps/quip/orb (`vConnectRaw`, `vDisconnect`, `renderVConn`, `renderVSteps`, `vBurst`).
- [ ] Modes: system proxy, TUN, local-only port; reconnect on mode change; admin warning (`vModeClick`, `vReconnect`).
- [ ] Show route computer→tunnel→internet, actual exit IP/location, local proxy address/copy/instructions (`renderVConn`).
- [ ] Show live download/upload rate, totals, connection duration, delay and 60-point canvas chart (`vpn://stats`, `drawVChart`).
- [ ] Show subscription used/total/remaining/expiry and ten-minute auto refresh (`renderVQuota`, `quotaAuto`).
- [ ] Bulk real-delay test with progress, sort fastest-first, connect fastest (up to three fallback attempts) (`realTest`, `vSortVisible`, `vConnectBest`).
- [ ] Delete broken configs or confirm-delete visible configs (`vPrune`, `vClear`).
- [ ] Inspect/copy parsed core JSON, original link, SNI/path/fingerprint/ALPN/flow/etc (`renderVDetail`, `vpn_inspect`).
- [ ] Core status/download/open-core-folder/reset advanced settings (`loadCore`, `renderCore`, `vpn_core_download`, `vpn_open_core_dir`, `vReset`).
- [ ] Advanced settings: port, tunnel/direct DNS, bypass `.ir`/internal, QUIC, Fragment, LAN, auto-reconnect, auto-connect (`renderVSettings`, `saveVOpts`, `saveVPrefs`).
- [ ] Automatic failover after unexpected loss (same profile then fastest other, max three retries) (`vFailover`).
- [ ] Header pill/sidebar dot/tray synchronization (`renderVBadge`, `toTray`, VPN listeners).

### Settings / تنظیمات
- [ ] Show app/version/channel/latest release/OS/arch/admin/core status (`loadAppInfo`, `renderSettings`, `setChannel`).
- [ ] Select first page and dashboard measurement mode; persist auto-update preference (`setStart`, `setMode`, `setAutoUpd`).
- [ ] Replay onboarding (`openOnb`, `setOnb`).
- [ ] Show proxy state; relaunch elevated; restore leftover proxy; kill leftover cores (`refreshProxyInfo`, `relaunchAdmin`, `vpn_restore_proxy`, `vpn_kill_leftovers`).
- [ ] Jump to VPN settings and focus quick cards (`data-goto`, `data-set-focus`).
- [ ] Export every `py:` localStorage record as JSON (`setExport`).
- [ ] Import JSON records and reload (`setImport`).
- [ ] Reset all `py:` data with confirmation/reload (`setReset`).
- [ ] External Releases/site/social links (`openUrl`, `[data-open]`).

### Updater / به‌روزرسانی
- [ ] Check current/latest GitHub release including prerelease channel (`fetchLatest`, `checkUpdate`).
- [ ] Show header update pill and settings release status; retry/update notification logic (`checkUpdate`, `hupd`, `renderSettings`).
- [ ] Open release/download page; updater explicitly checks and does not install (`openUrl`).

### Backup/restore / پشتیبان و بازگردانی
- [ ] JSON export of all `py:*` values (`setExport`).
- [ ] JSON import of valid `py:*` string values (`setImport`).
- [ ] Full local-data reset, including reload (`setReset`).

### Troubleshooting / عیب‌یابی
- [ ] Central UI/Rust log capture, 1500-item cap, unseen-error badge (`uiLog`, `addLog`, `updLogBadge`).
- [ ] Load historical Rust logs and live `log://entry` stream (`initLogs`).
- [ ] Filter logs by level/search/follow, render counts (`filteredLogs`, `renderLogs`).
- [ ] Copy all logs, save timestamped TXT, clear logs (`logCopy`, `logSave`, `logClear`).
- [ ] Network diagnose/repair and VPN admin/core/leftover recovery (`netDiagnose`, `netFix`, `relaunchAdmin`, `loadCore`, `setFixProxy`, `setKill`).
- [ ] Human-readable toasts/errors and global `error`/`unhandledrejection` capture (`toast`, `uiLog`).
- [ ] Onboarding explanations of telemetry, filtering statuses, VPN, games, speed, DNS, operators, logs, shortcuts (`ONB`, `drawOnb`, `openOnb`).

### Tray / کنار ساعت (`tray.html`)
- [ ] Custom tray popup window with status hero, delay, connection duration, mode and local proxy address (`render`, `drawGraph`).
- [ ] Open/hide tray UI, connect/disconnect, add-config route, choose profile, connect fastest, test all (`toggle`, `act`, delegated `data-a`).
- [ ] Config picker drawer/sheet, search, sorted delay badges, selected/live state (`openSheet`, `renderList`).
- [ ] Copy local proxy address (`copyText`).
- [ ] Proxy/TUN/local mode switch and main-window synchronization (`toMain`, `data-m`).
- [ ] Subscription quota display, traffic rates/totals and live graph (`render`, `vpn://stats`).
- [ ] Two-step delayed full quit while connected; Escape closes sheet/hides; body context menu disabled (`renderQuit`, key handler).
- [ ] Tray error/refresh/open/state event handling and 2.5-second status fallback polling (`tray listeners`, `refresh`).

## 6. Keyboard shortcuts and window behavior

- Number keys `1`–`9` switch the first nine sidebar tabs; `0` maps to the tenth tab (settings). Disabled while typing in input/textarea/select/contenteditable, while onboarding or custom-game modal is open, or with Ctrl/Alt/Meta. Main handler: `main.js:124–133`.
- `Enter` adds site (`siteIn`), adds VPN input when single-line/no Shift, submits custom game editor on input, and in tray toggles connection when body/Go button is focused.
- `Escape` closes onboarding (`onbKey`), closes custom-game modal, and tray closes sheet or hides tray.
- Ctrl/Cmd `+`, `=`, `-`, `_`, `0` zoom shortcuts are prevented; Ctrl+wheel and gesture zoom are prevented.
- Custom-game modal closes on backdrop click; tutorial/modal controls are keyboard-aware.
- VPN tab accepts Ctrl+V/paste of protocol links outside a text input; VPN import area supports drag/drop.
- `[data-win="minimize"]` calls current Tauri window `.minimize()`; `[data-win="close"]` calls `.close()` (title says close leaves program in tray). The decorated titlebar is implemented by `data-tauri-drag-region`; window controls are custom because decorations are false.
- The app uses tray IPC/event routing rather than normal close semantics (`tray_action`, `tray://toggle`, `tray://goto`, `tray://select`, etc.). Tray full quit is armed for a second click within 3 seconds when connected so users do not accidentally terminate VPN.

## 7. `games.js` deep dive

- Catalog construction is an IIFE. It publishes `window.PY_GAMES = { GAMES, CATS }`.
- `C`/`CATS` is an object of category key → Persian label: `fps` “شوتر”, `br` “بتل رویال”, `moba` “MOBA”, `sport` “ورزشی و ریسینگ”, `mmo` “MMO و نقش‌آفرینی”, `surv` “بقا و سندباکس”, `strat` “استراتژی و کارتی”, `fight` “مبارزه‌ای”, `mobile` “موبایل”, `party` “پارتی و دیگر”, `sim` “شبیه‌ساز”.
- `R` region dictionary fields are 3-tuples `[Persian region label, TCP host, port]`: `bh`, `uae`, `fra`, `irl`, `lon`, `par`, `sto`, `mil`, `mum`, `sg`; `tlv` is defined then deleted. Hosts are AWS DynamoDB regional endpoints (`dynamodb.<region>.amazonaws.com`) and all default to port 443.
- `P` profile dictionary values are either a region tuple array or `'steam'`: `me_eu`, `eu`, `eu_me`, `asia_me`, `riot`, `valorant`, `bnet`, `supercell`, `clashroyale`, `brawlstars`, `hoyo`, `hypixel`, `rockstar`, `ubi`, `ea`, `epic`, `bungie`, `roblox`, `chess`, `steam`. Special tuple fields are the same `[label, host, port]` shape, for Riot/Battle.net/Supercell/HoYoVerse/Minecraft/Steam-like endpoints.
- Source `L` contains **316 entries**, one duplicate name (`The Finals` appears twice); `seen` deduplicates by name, yielding **315 catalog games** in `GAMES`.
- Each standard output object is exactly `{ name, cat, servers, profile }`, except Steam games use `{ name, cat, steam: true, servers: [], profile }`. `name` is display name and dedupe key; `cat` is category key; `servers` is the tuple list (empty for Steam); `steam` is a boolean only on Steam-profile games; `profile` is `{ badge, studio, genre, color }`.
- `PROFILE` supplies explicit profile fields for 15 named games (`Valorant`, `Counter-Strike 2`, `League of Legends`, `Dota 2`, `PUBG Mobile`, `Fortnite`, `Apex Legends`, `Minecraft (Java)`, `GTA Online`, `EA Sports FC 25`, `Clash Royale`, `Genshin Impact`, `Overwatch 2`, `Rainbow Six Siege`, `Rocket League`). Others use fallback badge (first up to four initials), studio `Online`, category genre, color `#f5e123`.
- There is **no image/icon URL or per-game icon file** in catalog data. `renderGList` resolves the list icon as the first ASCII alphanumeric character in `name`, uppercased, or `◈`; `openGameProfile` uses `profile.badge` text and CSS gradient background (`profile.color` → `#7c5cff`).
- Stable ID: there is **no stable catalog ID**. Game identity is display `name`; custom games receive no separate stable ID (their `name` is identity). Live server IDs are ephemeral `s0`, `s1`, etc. for the current live session; de-dupe ping IDs are ephemeral `u0`, `u1`, etc.
- Ping targeting: non-Steam games use `servers` region tuples. `srvMethod` uses tuple field 4 or defaults standard catalog rows to `tcp` and custom rows to `auto`. Steam games call `steam_servers` and map data centers through `DC` (dxb, fra, ams, vie, waw, sto, ist, par, lhr, mad, bom, sgp, hel, lux) to Persian names; max 10 cached servers for regular test and 12 for live. Batch tests dedupe `host:port:method` and fan results back to every game/region.
- Custom game server data is persisted in `py:customGames` as `{name, servers}`, where each server is `[region, host, port, method]`; selection names are persisted in `py:games`. Live interval is `py:liveInt`. Actual `gRes`/live samples are in-memory only and are not persisted.

## 8. VPN UI deep dive (`main.js`)

- State/persistence model: `vpn.profiles` (`{id,name,proto,host,port,net,sec,engine,detail,raw,sub}`), `vpn.subs` (`{id,name,url,info,updated}`), selected ID, options, delay result map, preferences, status, core, traffic, chart histories, batch/progress, connect-step state. Profile IDs are generated by `vid()` (`p` + timestamp/random), not deterministic.
- Config list rendering: `renderVGroups` owns `#vGroups`; `renderVRows` owns `#vRows`, `#vSum`, `#vFindWrap`, `#vProg/#vProgBar/#vProgTxt`; `renderVDetail` owns `#vDetail`; `renderVQuota` owns `#vQuota`. `vVisible`, `vInGroup`, `vMatch` implement group/search filtering. Each row uses `data-id`, `data-act=connect|info|del`; row click selects, connect icon connects, info toggles details, delete removes non-live row, double click connects.
- Add/paste/subscription: `vImport` splits lines into HTTP(S) subscription URLs vs link text; `addSub` invokes `vpn_fetch_sub`, replaces profiles belonging to that subscription and saves metadata; manual links call `vpn_parse`; `addProfiles` dedupes by raw link and persists. `#vIn/#vAdd/#vDrop` own textarea/button/drop interactions; empty Add reads clipboard; Ctrl+V outside text fields imports protocol-looking text; drag/drop accepts text or files <2 MB.
- Delete/update/bulk/sort/fastest: group delegated handler owns subscription update/delete; `realTest` invokes `vpn_delay_test`, tracks `#vProg`, stores results in `py:vpnDelay`; `vSortVisible` reorders visible profiles by real delay (untested middle, broken last); `vConnectBest` tests if stale, ranks fresh working rows, disconnects current and tries up to three; `vPrune` removes known-bad and `vClear` performs two-step visible delete while preserving live profile.
- Connection card: `renderVConn` owns `#vConn`, `#vBtn`, `#vKick`, `#vState`, `#vName`, `#vMeta`, `#vQuip`, `#vRoute`, `#vRouteMid`, `#vRouteEnd`, `#vSteps`, `#vStats`, `#vUp/#vDown/#vDelay/#vTime`, `#vChartWrap/#vPeak/#vTot`, `#vAddr/#vAddrTxt/#vAddrHow`, `#vSideDot`; `vConnectRaw` invokes `vpn_connect` with raw link/options; `vDisconnect` invokes `vpn_disconnect`. State transitions are `off`, `busy`, `on`, `err`; real “on” comes from tunnel status/check, not just button click.
- Mode switch: `renderVSettings` owns `#vMode`, `#vPort/#vDns/#vDDns`, advanced checkboxes; `vModeClick` persists `proxy|tun|local`, guards admin requirement for TUN, and reconnects a live tunnel. `#vModeNote` is rendered by `renderVConn`.
- Stats/charts: `vpn://stats` updates `vpn.traffic` and 60 newest-first arrays; `drawVChart` owns canvas `#vChart` and legend labels `#vPeak/#vTot`; `#vDown/#vUp/#vTime/#vDelay` show rates/duration/health delay. `vHealth` runs `vpn_check` every 30 seconds while connected.
- Details: `renderVDetail` builds fields for address, port, transport, security, SNI, Host header, Path/serviceName, fingerprint, ALPN, Flow, SS method, early data, insecure, group. `#vDetail` delegated actions copy raw link or invoke `vpn_inspect` and copy JSON; close clears `vpn.info`.
- Quota: `renderVQuota` owns `#vQuota`, computes live usage from connection totals plus subscription info, remaining percentage/expiry, refresh button `data-qr`; `quotaAuto` refreshes after connect and every 10 minutes.
- Core controls: `renderCore` owns `#coreInfo/#vCoreMiss/#coreUp`; `loadCore` invokes `vpn_core_info`; core download listens to `vpn://core` then invokes `vpn_core_download`; `#coreDir` invokes `vpn_open_core_dir`.

## 9. `style.css` structure

### Tokens

`:root` declares: `--y`, `--y-2`, `--y-bg`, `--y-line`; backgrounds `--b0`, `--b1`, `--b2`, `--b3`; `--line`; text `--t1`, `--t2`, `--t3`; semantic `--good`, `--warn`, `--bad`; semantic backgrounds `--bad-bg`, `--good-bg`, `--warn-bg`; `--mono: "JetBrains Mono", ui-monospace, monospace`; `--ease: cubic-bezier(0.16,1,0.3,1)`; type scale `--fs-xs:12px`, `--fs-sm:13px`, `--fs-base:14px`, `--fs-md:16px`, `--fs-lg:22px`, `--fs-xl:28px`. Global rules set `box-sizing`, hidden behavior, minimum readable scale, focus ring, scrollbar, RTL body.

### Fonts

`index.html` first links `vendor/fonts.css` with `onerror` removal, then Google Fonts CDN Vazirmatn (400/500/700/800) and JetBrains Mono (400/500/700) fallback. In the extracted tree `ui/vendor/fonts.css` is absent, so the CDN link is the effective declared fallback unless packaging supplies it at build time. `style.css` contains **no `@font-face`**. Body stack is `Vazirmatn,Tahoma,"Segoe UI",system-ui,sans-serif`; `.num` and `--mono` use JetBrains Mono. `docs/index.html` separately links CDN Vazirmatn (400/500/700/900) and JetBrains Mono (400/600/800).

### Layout approach

The shell is CSS Grid: `.app` rows `auto 1fr auto`; `.layout` columns (final override 232px + 1fr); sidebar is Flex column; main is scrollable. Dashboard/chart, games, speed, network/settings, VPN hero/steps/stats/list, modal/editor, cards and tray use combinations of Grid/Flex. Responsive media queries collapse multi-column grids to one/two columns at 980/900/700/1100/1180/1000px. RTL is achieved through document direction, logical `margin/padding/inset` properties, and explicit LTR number/code islands.

### Top-level section comments (exact comment headings/labels)

- `PacketYellow dark UI`
- `axis labels live in HTML so they never get stretched by the SVG`
- `v0.3`
- `splash`
- `onboarding`
- `onboarding art`
- `motion v0.3.1` (multi-line block)
- `the log is rebuilt every second: only the newest row should animate, not all 10`
- `custom command-deck motion: calm at rest, alive on focus`
- `Persian placeholders inside LTR (mono) inputs were rendered scrambled`
- `v0.3.1: log tab, notes, speed error`
- `v0.3.2`
- `game search grew to the full panel height: .in has flex:1 and .gpanel is a flex column`
- `auto mode: show which method is actually running`
- `v0.4: VPN client`
- `v0.4: custom games + live`
- `VPN v0.4.1: v2rayN-style table + details + settings`
- `custom game editor v2`
- `v0.5.1: beta badge, version, settings tab`
- `VPN state pill in the title bar (same colours as the tray icon)`
- `subscription quota`
- `VPN (v0.5.4 layout: connect · configs · advanced)`
- `release channel badge (from GitHub: Release = ریلیز, Pre-release = بتا)`
- `v0.5.4 · VPN redesign + motion pass`
- `sidebar: labels never wrap, badges never get squeezed (the "VPN و کانفیگ‌ها / بتا" overlap)`
- `segmented controls: sliding thumb (set from JS; plain highlight until it is measured)`
- `VPN tab`
- `the orb`
- `text side`
- `route strip: you -> tunnel -> internet`
- `live steps (real events from Rust: vpn://step)`
- `stats tiles`
- `import drop zone`
- `test progress`
- `config list (cards instead of the old table)`
- `empty state`
- `social (v0.5.4)`

## 10. localStorage / persisted frontend state keys

All app state is JSON under the `py:` prefix via `store.get/set`; tray reads the same origin. Keys found in code:

- `py:customTarget` — custom dashboard target object/null.
- `py:targetName` — selected dashboard target name.
- `py:modePref` — dashboard preference `auto|tcp|http`.
- `py:sites` — site URL list.
- `py:games` — selected game display names.
- `py:customGames` — custom game objects and server tuples.
- `py:gmTutSeen` — custom-game tutorial seen flag.
- `py:liveInt` — live-game interval (500/1000/2000).
- `py:speedHist` — up to 15 speed history entries.
- `py:speedBudget` — 3/10/25 MB.
- `py:vpnProfiles` — parsed VPN profile list.
- `py:vpnSubs` — subscription metadata/list.
- `py:vpnSel` — selected profile ID (tray also writes it directly).
- `py:vpnOpts` — mode, port, bypassIran, remoteDns, directDns, blockQuic, allowLan, fragment.
- `py:vpnDelay` — per-profile real delay/error/timestamp results.
- `py:vpnPrefs` — autoReconnect/autoConnect.
- `py:tunnels` — legacy old tunnel textarea; consumed once and cleared during migration.
- `py:onboarded` — onboarding completion step/version marker.
- `py:chan:<version>` — last known GitHub release channel for a version (dynamic key).
- `py:startTab` — initial tab.
- `py:autoUpdate` — two-hour update-check preference.

Transient/non-persisted state includes dashboard samples/log items, game results/live samples, DNS results, network info, VPN status/traffic/core/chart history, current search/group/modal state, and UI toast/splash state. `setExport` exports all keys beginning `py:` rather than a hard-coded subset.

## 11. Risk list for a visual redesign

1. Renaming/removing any of the 302 HTML IDs or the 257 literal JS-referenced IDs breaks direct `$()` lookups; preserve generated/dynamic ID patterns too.
2. The `#tab-` + `data-tab` convention, `.nb` `aria-selected`, `.tab.on`, and numeric keyboard order are a coupled navigation contract.
3. Every `data-*` attribute in the generated contract is behavior-bearing (`data-tab`, `data-win`, `data-goto`, `data-open`, `data-m`, `data-b`, `data-i`, game/VPN row action attributes, log filters, editor field attributes); changing names or value shapes breaks delegated handlers.
4. JS queries a small but critical class set (`.nb`, `.tab`, `.seg`, `.tgt`, `.gm-row`, `.vmore`, `.onb-body`, tray `.it`); visual replacement must retain these hooks or update all selectors.
5. Direct event assignments are attached at startup to exact IDs; replacing nodes after initialization can silently remove handlers unless the replacement is followed by re-binding.
6. Many list/table/panel bodies are generated with `innerHTML`; a redesign that changes generated `data-*`, button nesting, or closest() ancestry breaks profile, connect, delete, copy, test, and live actions.
7. VPN connection truth is tied to Rust event names, command payloads, profile raw links, status `raw`, mode values (`proxy|tun|local`), progress indices, and delay result indices; changing presentation must not alter those schemas.
8. Game identity is display name only, with no stable catalog ID; changing catalog names breaks `py:games`, custom-game collision checks, profile lookup, result matching, and live selection.
9. Game region tuples and `host:port:method` de-duplication are measurement semantics, not decorative data; do not remove/rename `servers`, `steam`, `profile`, tuple positions, or categories.
10. CSS `[hidden]{display:none!important}` is relied on throughout; replacing hidden/`aria` state with only opacity can leave inactive panels interactive or visible.
11. CSS state selectors (`.vconn[data-state]`, `.vconn[data-step]`, `[data-st=...]`, `aria-checked`, `aria-pressed`, `.live`, `.sel`, `.best`, `.bad/.warn/.good`) drive status colors/animation and must survive.
12. RTL relies on logical properties plus explicit LTR number/code fields; generic `direction:ltr` or flex-order changes can scramble Persian labels, addresses, ports and charts.
13. The custom titlebar requires `data-tauri-drag-region` and exact window action values; removing it breaks dragging/minimize/close and tray behavior.
14. Canvas/SVG chart IDs and dimensions/coordinate assumptions (`#chart`, `#glChart`, `#vChart`, `#spark`) are hard-coded in render functions.
15. The sidebar live-mini, header pills, footer, update pill, VPN badge, and log badge are global surfaces updated from network/VPN/log events; hiding them can make core state invisible even if page panels work.
16. The app uses Google CDN fonts as fallback and has no CSS `@font-face`; redesigns must account for missing local vendor fonts and font-loading/layout shifts.
17. Persistent JSON formats are user data: changing `py:vpnProfiles`, `py:vpnSubs`, `py:vpnDelay`, `py:vpnOpts`, custom games, speed history, or import/export semantics can orphan existing configs/results.
18. Tray is a separate HTML window sharing localStorage and Tauri events; changes only in `index.html` do not update tray layout, selectors, or event semantics.
19. External link routing uses delegated `[data-open]` and Tauri opener/fallback logic; replacing buttons with plain anchors changes intended desktop behavior.
20. Accessibility behavior is coupled to `role=tab`, `role=radio`, `aria-selected`, `aria-checked`, `aria-pressed`, dialog attributes, labels and keyboard handlers; preserve semantics while restyling.
21. Log rendering and error capture rely on `#logView`, `#logBadge`, `#logFollow`, global window error/rejection hooks, and `log://entry`; removing the log surface eliminates troubleshooting evidence.
22. Updater is notification-only (does not install); a redesign must not imply or accidentally remove release channel/latest-version states.
23. Modal/drawer close paths (Escape, backdrop, explicit close, tray sheet) are separately wired; a new overlay stacking context can trap focus or prevent close clicks.
24. `vDrop` drag/drop and document-level paste can conflict with redesigned editable controls; preserve input-target guards and protocol detection.
25. The code intentionally throttles rendering with `requestAnimationFrame` and limits logs/charts; removing those limits may make high-frequency VPN/game events expensive.
