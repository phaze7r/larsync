# State (2026-11-25)

**Now:** plan `docs/superpowers/plans/2026-11-25-router-read.md`. Task 1 done. Task 2 not started: waits for user "go".

| Item | Status |
|---|---|
| Design | Approved. Approach A, direct HTTP |
| TUI restyle like copyzer | Done. 3 tabs, Omarchy colors, built-in fallback |
| Task 1 login client | Done, lead reviewed. **Fake router only** |
| Task 2 login window | Next |
| Task 3 Wi-Fi state, devices | After 2 |
| Neighbour scan, PC tests, changes, Undo, Match bands, release | Later, own plans |

Last check: `fmt` and `clippy` clean, 25 tests pass. Nothing committed; repo has no commits.

## Not proven
- Real login, good-login answer, logout address, one-session limit
- Query parameters for the device call
- Neighbour scan (may disconnect all devices), every settings write
- Band Steering write field, WlanBasic page (may hold passwords, not opened)
- Windows build and run, HTTP timeouts, screens under 50 columns

## Open Wi-Fi diagnosis (not finished)
- PC adapter lists 2.4 GHz only: channel 6, 20 MHz, -54 dBm
- Ping to router 71 ms average (1 to 290), 0 of 20 lost, while this PC pulled about 20 Mbit/s. Not an idle test
- Cause not found. Still needed from user: what is slow, do band passwords match (same/different only), idle retest
- No router setting changed
