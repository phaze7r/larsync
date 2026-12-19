# Handoff

Read first: `CLAUDE.md` (rules, team), `STATE.md`, design and plan in `docs/superpowers/`, router map `docs/eg8145v5.md`.

## Next step
1. User says "go".
2. Lead gives **Task 2 only** to one sub engineer (Sonnet 5.5, medium). Caveman talk. No commit unless user asks.
3. Lead reviews code, reruns checks, looks at the real screen.
4. User logs out of the router in the browser, then logs in once in the TUI. One try: page says 3 wrong tries lock.
5. Write the real answers into `docs/eg8145v5.md`, fix wrong guesses, then Task 3.

## Know this
- Login client: `src/router/eg8145v5.rs`. `login()`, `Session::get/post/logout`. Its `#[allow(dead_code)]` in `src/router/mod.rs` goes away when used.
- `Session` blocks any `.cgi`, neighbour scan, WlanBasic, WlanAdvance. The scan plan lifts the scan block.
- If a login request dies half way, app says "not reachable", but the try may still count.
- `ureq` and `base64` keep password copies we cannot wipe. HTTP is not encrypted on the LAN.
- Router: mode `COMMONEBG2`, account `Epuser`, 2.4 GHz = `WLANConfiguration.1`, 5 GHz = `.5`.
- Page code had no router speed test that we saw: 5 GHz speed stays "unmeasured" when the PC cannot test it.
- Only the user types passwords. Agents never contact the real router. Ask before the first neighbour scan.
- Copyzer source for style, read only: `~/rescue-batcillos/Work/Github/copyzer`.
- The browser extension guard blocks page text with query strings; do not work around it.

Check: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`
