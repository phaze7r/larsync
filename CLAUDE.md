# larsync

Open-source Rust TUI that finds why Wi-Fi is slow and fixes it through the router.
The name uses the Pashto word *lar* (لار, "path"). Linux and Windows. First router: Huawei EG8145V5.

## Commands

- Run: `cargo run`
- Check: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`

## Layout

- `src/main.rs`: terminal setup and event loop
- `src/app.rs`: state, button actions, key handling
- `src/ui.rs`: drawing only; no logic or I/O
- `src/theme.rs`: colors from the Omarchy theme, built-in fallback; loaded once at startup
- `src/router/`: router data types and drivers

## Buttons

- Test: download, upload, idle and loaded ping, jitter, loss
- Scan: neighbour networks per channel on both bands, marked Looks free, Light, Crowded or Not scanned; rank them; warn first, as a scan may drop Wi-Fi
- Fix: show the change, ask, apply, retest, revert unless clearly better
- Devices: name, band, link speed, signal, time online; flag unknown ones
- Game: watch ping, jitter and loss; say whether Wi-Fi, a busy line or the internet is at fault
- Undo: restore the previous settings

## Rules

- Never save, log or print the router password. Masked input, memory only, wiped after use.
- Only contact the router on the local network, apart from speed and ping tests.
- Never commit real MACs, IPs, Wi-Fi names, serial numbers or passwords. Use made-up test data.
- Always save the old settings before changing any, and show manual recovery steps if Wi-Fi does not return.
- Compare several test runs before and after; one run is too noisy to judge a channel.
- The PC may not support 5 GHz. Call 5 GHz results unmeasured when it cannot test them.
- The router reports link speed per device, not data use. Label it that way.
- Ask before creating the public repo, pushing or publishing.

## Band Steering rule

Band Steering needs **2.4 GHz and 5 GHz to match**: same SSID name, same password, same security
(WPA2 + AES). With one name and two passwords, phones try 5 GHz, get rejected and keep reconnecting.

- Check for a mismatch before enabling Band Steering, and before blaming channels.
- Never enable Band Steering until the match is confirmed.
- The user can fix a mismatch in the TUI (Match bands) or in the router page first.
- Match bands: type the password once (masked), show the changes without it, confirm, then write
  the same name, password and security to both bands, 5 GHz first. Warn that Wi-Fi will drop
  and that this PC may need the password again.
- If the router does not expose passwords, treat the match as unknown, not as a pass. Ask the user
  to confirm or run Match bands.
- Two different names are valid only with Band Steering off.

## Version 0.1

EG8145V5 only:

- Log in and log out
- Devices: list, with band and time online
- Scan: rank channels on both bands
- Channel change: channel and width, with confirmation
- Match bands: name, password and security
- Band Steering on/off, blocked until the bands match
- Test before and after a channel change, and Undo

Undo covers channel, width, SSID, security and Band Steering. It cannot restore an old password
the router does not expose, so say so before Match bands.

After 0.1: Game mode, generic mode, other routers.

## Other routers

Support is by router model and firmware, not only by ISP. After EG8145V5 works, extract a small
driver interface from it: detect, log in, then optional abilities (devices, settings, scan, change).
Buttons a driver does not support are greyed out. Drivers are compiled in through reviewed pull requests.

## Team

- Lead: top of the world network engineer. Brainstorm, plan, give out tasks, review.
- Sub engineers: top of the world network sub engineers. Sonnet 5.5, medium effort, do the work.
- One sub engineer, one task at a time. Lead reviews before the next task.
- Each sub engineer uses the skills that fit its task.
- All talk caveman style: short, plain words. Code, commands, errors and safety warnings stay exact.
- Each task ends with its markdown updated: status, decisions, what is untested.
- Each task also updates `STATE.md` and `HANDOFF.md`.

## Build order

1. [x] Screen and buttons (placeholders; restyled like copyzer: header, tabs 1/2/3, main, footer; Match bands and Band Steering still to add). Windows build not checked.
2. [ ] Prove EG8145V5 access: log in, read devices, scan, change a channel and restore it
3. [ ] Devices, Scan and Test (read-only)
4. [ ] Channel change and Undo
5. [ ] Match bands and Band Steering
6. [ ] README, license, CI, release 0.1

Current plan: `docs/superpowers/plans/2026-11-25-router-read.md` (task 1 login client done, lead reviewed, tested against a fake only; task 2 next; nothing proven on the real router).
Router map: `docs/eg8145v5.md`. Design, approved 2026-11-25: `docs/superpowers/specs/2026-11-25-larsync-design.md`.
Step 2 is unproven: the router pages are undocumented. If direct HTTP fails, drive a hidden browser.

Manual router steps: the `nayatelbooster` skill in `.claude/skills/`.
