# larsync design (approved 2026-11-25)

**Why:** Nayatel home users on crowded Wi-Fi find a better channel so games and videos run well.
**Goal:** one Rust TUI file per system, Linux and Windows. EG8145V5 only.
**Not goals:** whole router website, other routers, background service.
**Failure if:** password leaks, Wi-Fi left broken, or a worse channel is kept.

## Approaches
- A. Direct HTTP in Rust: small, same on both systems, firmware may break it. **Chosen: lead's reading of "inside the TUI".**
- B. Hidden browser: easier login, heavy, needs Chrome or Edge.
- C. Both: wider cover, two systems to test.

If A fails login proof: stop and ask about B.

## Screens
- Login: address (found from gateway, editable), username, masked password. HTTP warning. One try per Enter, no auto-retry. Password in memory only, wiped after use. Log out on quit.
- Main: health line, 2.4/5 GHz channel and width, device table, buttons as in CLAUDE.md.

## TUI style

Same look as the author's copyzer: solid theme background, four bordered boxes (header with
version and `No router` badge, tabs `[1] Devices │ [2] Scan │ [3] Test`, main, footer with
status then key hints), muted borders and hints, accent for the selected tab, centered muted
empty-state text. Colors come from the Omarchy theme (`colors.toml`) with a built-in fallback
(used on Windows). Footer grows to two lines at 80x24 so no hint is cut.

## Flow (one yes per change)
Bands match check -> test -> warn, scan -> rank -> show old and new, yes -> save old -> apply -> wait for devices -> test -> keep only if clearly better, else restore.
- Band the PC can use: 3+ tests before and after (ping, jitter, loss, download, upload).
- Band it cannot: router signal and link rate only, shown as "speed unmeasured". Worse or devices gone: restore. Else user picks Keep or Undo; no answer: restore.
- Before any channel change, a fail-safe must exist if the PC itself loses Wi-Fi: reconnect, then restore; else show manual steps.

## Neighbour scan (core feature)
- Sources: router scan for 2.4 and 5 GHz; PC scan as well, for bands its adapter supports. Same network (BSSID) counts once. Own networks left out.
- Router scan: warn it may disconnect all devices, yes first. Reconnect and log in again once if the session is lost; no repeat after a wrong password.
- Show per channel: networks, strongest signal, label. Labels: Looks free, Light, Crowded, Not scanned. Never "empty": lists miss width, hidden airtime and non-Wi-Fi noise.
- Score: each neighbour adds weight by signal (strong = more) and by overlap. 2.4 GHz at 20 MHz: channels under 5 apart overlap; recommend only 1, 6 or 11. 5 GHz: count the whole 40 or 80 MHz block; neighbour width unknown, so also show the score if every neighbour is 80 MHz.
- Only channels the router allows for its current Regulatory Domain. DFS channels labelled and not recommended by default. 165 labelled: 20 MHz only.
- Scan failed or returned nothing: Not scanned, no recommendation.
- Scan 3 times if it does not disconnect devices, else once; use the worst reading per channel.
- Best channel is a suggestion. Test before and after still decides.
- Tests: made-up neighbours for overlap, 80 MHz block, duplicates, own network, failed scan.

## Parts
- `src/router/eg8145v5.rs`: HTTP and parsing, same on both systems.
- PC checks: own Linux and Windows code.
- Slow work off the UI thread.

## Build order
1. Read-only proof: log in, Wi-Fi state, devices, log out
2. Neighbour scan, ranking
3. PC tests, Linux then Windows
4. Channel change and Undo
5. Match bands, Band Steering
6. CI for both systems, README, license, release

## Left to builder
HTTP crate, layout, score weights, time limits.

## Unproven
Rust login, every write, neighbour scan, Windows run, other firmware.
