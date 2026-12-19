# Router Read Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Log in to an EG8145V5 from the TUI, show Wi-Fi state and devices, log out. Read only.

**Architecture:** `src/router/eg8145v5.rs` holds a blocking HTTP client and parsing. A worker thread runs it; the UI gets results by channel. Pages are turned into named rows by matching `new X(...)` calls to `function X(args)`.

**Tech Stack:** Rust 2024, ratatui 0.30, ureq 3 (no default features), base64, zeroize.

**Spec:** `docs/superpowers/specs/2026-11-25-larsync-design.md`, `docs/eg8145v5.md`

Scope: design build order 1 only. Scan, tests and changes get their own plans.

## Global Constraints
- Password: masked, memory only, wiped (`Zeroizing`), never in logs, errors, `Debug`, args or env.
- Contact only a private, link-local or loopback IPv4 address, plain HTTP. No proxy, no redirects followed.
- One login POST per user Enter. Never retry. Page says 3 wrong tries lock.
- Never request: neighbour scan, WlanBasic, WlanAdvance, any `.cgi` except `login.cgi` and the logout one.
- Linux and Windows. No real MAC, IP, SSID, serial in repo. Fixtures made up. No commit unless the user asks.
- Subagents never log in to, or contact, the real router. Only the user does, in the TUI.

## Review Focus
- Password with `+ & = %`, spaces or non-ASCII: arrives intact (Task 1).
- Token reply with BOM or whitespace: trimmed; empty or non-alphanumeric token stops before the password is sent (Task 1).
- Wrong password vs locked vs unreachable: different plain messages, no retry (Task 1).
- Address `8.8.8.8` or a hostname: refused before any connection (Task 1).
- Commas, quotes, `\x3a` escapes inside page values: rows still line up (Task 3).

### Task 1: Login client

**Files:** Create `src/router/eg8145v5.rs`. Modify `src/router/mod.rs`, `Cargo.toml`, `docs/eg8145v5.md`.

**Interfaces produced:**
- `pub fn parse_address(s: &str) -> Option<SocketAddrV4>` (port default 80)
- `pub enum RouterError { BadAddress, Unreachable, BadToken, Rejected, Locked, Unexpected }` with `Display`; holds no response or request text
- `pub struct Session`; `pub fn login(addr: SocketAddrV4, user: &str, password: Zeroizing<String>) -> Result<Session, RouterError>`
- `Session::get(&self, path: &str) -> Result<String, RouterError>`, `Session::post(&self, path: &str) -> Result<String, RouterError>`, `Session::logout(self) -> Result<(), RouterError>`

Request order: POST `/asp/GetRandCount.asp` -> POST `/login.cgi` form `UserName`, `PassWord` = Base64 of UTF-8, `Language=english`, `x.X_HW_Token`, header `Cookie: Cookie=body:Language:english:id=-1`. Percent-encode every form value. Keep the returned cookie. Logged in = new cookie AND `GET /index.asp` is not the login page (`txt_Password` absent). Connect timeout 5 s, whole request 15 s, body cap 2 MiB.
Login page `LoginTimes` >= `errloginlockNum` after a failed try means `Locked`. Logout: `/logout.cgi` with a fresh token is an assumption, marked so in docs; drop the cookie even if it fails.

- [x] Failing tests against a `std::net::TcpListener` fake on 127.0.0.1: good login order and exact decoded form; special-character password; BOM token; empty token sends no `/login.cgi`; wrong password makes exactly one `/login.cgi`; locked; redirect to another host not followed; proxy env ignored; closed port is `Unreachable`; oversized body is an error; `Debug`/`Display` never contain the password or cookie
- [x] `parse_address` tests: accepts `192.168.0.1`, `10.0.0.1:8080`, `http://172.16.0.1/`; refuses `8.8.8.8`, `example.com`, `172.32.0.1`, empty
- [x] Run, see fail; implement; run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`
- [x] Update `docs/eg8145v5.md`: what client does, what is assumed

### Task 2: Login window

**Files:** Create `src/worker.rs`. Modify `src/app.rs`, `src/ui.rs`, `src/main.rs`, `CLAUDE.md`.

**Interfaces produced:** `enum Command { Login { addr, user, password }, Refresh, Logout }`, `enum Update { LoggedIn, Failed(RouterError), LoggedOut }` over `std::sync::mpsc`.

- [ ] Key `l` opens copyzer-style popup: address, username, masked password, the HTTP warning. Tab moves, Enter sends once, Esc cancels and wipes. Letters type into fields, not actions. Enter while busy does nothing
- [ ] Tests: typed `q` goes into the field; screen never shows the password; Esc and submit empty the field; busy Enter sends nothing; badge and status per result
- [ ] Event loop polls (100 ms) so updates show; quit logs out, waits at most 3 s
- [ ] User proves it on the real router (one try)

### Task 3: Wi-Fi state and devices

**Files:** Create `src/router/page.rs`. Modify `src/router/*`, `src/worker.rs`, `src/app.rs`, `src/ui.rs`, docs.

**Interfaces produced:** `page::rows(text: &str, ctor: &str) -> Vec<HashMap<String, String>>` (decodes `\xNN`, ignores rows whose value count does not match); `Session::wifi()`, `Session::devices()`.

- [ ] Tests: made-up page with quotes, commas, escapes, missing constructor, short row
- [ ] Wi-Fi state from `wlaninfo.asp` (`stWlan`, instance 1 = 2.4 GHz, 5 = 5 GHz); devices from `getassociateddeviceinfo.asp`. First real run prints field names and row counts only, to confirm the unknown query parameters
- [ ] Missing value shows `-`, never 0. Empty list is different from failed read
- [ ] Header shows band, channel, width. User proves it on the real router
