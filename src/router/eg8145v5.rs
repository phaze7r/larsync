//! EG8145V5 login client. Plain blocking HTTP, read only. See `docs/eg8145v5.md`.
//!
//! Password handling: our own copies (input, Base64, form body) are `Zeroizing`.
//! Copies inside `ureq` (its send buffer) and `base64` (stack scratch) are not ours and
//! are NOT wiped; they live only until freed or overwritten.

use std::fmt;
use std::net::{Ipv4Addr, SocketAddrV4};
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use ureq::Agent;
use zeroize::Zeroizing;

const BODY_CAP: u64 = 2 * 1024 * 1024;
const INITIAL_COOKIE: &str = "Cookie=body:Language:english:id=-1";

/// Why a router call failed. Plain words only: never router text, never the password.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouterError {
    BadAddress,
    Unreachable,
    BadToken,
    Rejected,
    Locked,
    Unexpected,
}

impl fmt::Display for RouterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::BadAddress => {
                "Address refused: use a home-network IPv4 address such as 192.168.x.x"
            }
            Self::Unreachable => {
                "Router not reachable: check the address and that this PC is on its network"
            }
            Self::BadToken => {
                "Router sent no usable login token: password not sent, nothing was tried"
            }
            Self::Rejected => {
                "Router refused the login: username or password is wrong. Do not retry blindly: 3 wrong tries lock it"
            }
            Self::Locked => {
                "Router login is locked after too many wrong tries: wait for it to unlock before trying again"
            }
            Self::Unexpected => "Router answered in a way this tool can not use: nothing changed",
        })
    }
}

impl std::error::Error for RouterError {}

/// Accepts `192.168.0.1`, `10.0.0.1:8080`, `http://172.16.0.1/`. Only private,
/// link-local or loopback IPv4. Port defaults to 80.
pub fn parse_address(s: &str) -> Option<SocketAddrV4> {
    let s = s.trim();
    let s = s.strip_prefix("http://").unwrap_or(s);
    let s = s.strip_suffix('/').unwrap_or(s);
    let (host, port) = match s.split_once(':') {
        Some((h, p)) => (h, p.parse::<u16>().ok().filter(|p| *p != 0)?),
        None => (s, 80),
    };
    let ip: Ipv4Addr = host.parse().ok()?;
    (ip.is_private() || ip.is_link_local() || ip.is_loopback())
        .then_some(SocketAddrV4::new(ip, port))
}

fn agent() -> Agent {
    Agent::new_with_config(
        Agent::config_builder()
            .proxy(None) // never read HTTP_PROXY and friends
            .max_redirects(0) // a 302 is an answer, not a trip elsewhere
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(5)))
            .timeout_global(Some(Duration::from_secs(15)))
            .build(),
    )
}

/// Logged-in router. Holds the session cookie only; wiped on drop.
pub struct Session {
    agent: Agent,
    base: String,
    cookie: Zeroizing<String>,
}

impl fmt::Debug for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Session { .. }")
    }
}

struct Reply {
    status: u16,
    cookie: Option<String>,
    body: String,
}

fn send(
    agent: &Agent,
    base: &str,
    path: &str,
    cookie: &str,
    form: Option<&[u8]>,
    post: bool,
) -> Result<Reply, RouterError> {
    let url = format!("{base}{path}");
    let res = if let Some(form) = form {
        agent
            .post(&url)
            .header("Cookie", cookie)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .send(form)
    } else if post {
        agent.post(&url).header("Cookie", cookie).send_empty()
    } else {
        agent.get(&url).header("Cookie", cookie).call()
    };
    let mut resp = res.map_err(|e| match e {
        ureq::Error::BodyExceedsLimit(_) => RouterError::Unexpected,
        _ => RouterError::Unreachable,
    })?;
    let status = resp.status().as_u16();
    let cookie = resp
        .headers()
        .get("set-cookie")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(';').next())
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty());
    let bytes = resp
        .body_mut()
        .with_config()
        .limit(BODY_CAP)
        .read_to_vec()
        .map_err(|e| match e {
            ureq::Error::BodyExceedsLimit(_) => RouterError::Unexpected,
            _ => RouterError::Unreachable,
        })?;
    Ok(Reply {
        status,
        cookie,
        body: String::from_utf8_lossy(&bytes).into_owned(),
    })
}

/// Token from GetRandCount.asp: trim BOM and whitespace; letters and digits only.
fn fetch_token(agent: &Agent, base: &str, cookie: &str) -> Result<String, RouterError> {
    let r = send(agent, base, "/asp/GetRandCount.asp", cookie, None, true)?;
    if r.status != 200 {
        return Err(RouterError::Unexpected);
    }
    let t = r
        .body
        .trim_matches(|c: char| c == '\u{feff}' || c.is_whitespace());
    if t.is_empty() || t.len() > 128 || !t.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err(RouterError::BadToken);
    }
    Ok(t.to_string())
}

/// Append `s` to `out` percent-encoded (everything but unreserved), no temp copies.
fn push_encoded(out: &mut String, s: &str) {
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
}

fn number_after(page: &str, name: &str) -> Option<u32> {
    let rest = &page[page.find(name)? + name.len()..];
    let rest = rest.trim_start_matches(|c: char| {
        c == '=' || c == ':' || c.is_whitespace() || c == '\'' || c == '"'
    });
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    rest[..end].parse().ok()
}

pub fn login(
    addr: SocketAddrV4,
    user: &str,
    password: Zeroizing<String>,
) -> Result<Session, RouterError> {
    let a = parse_address(&addr.to_string()).ok_or(RouterError::BadAddress)?;
    let agent = agent();
    let base = format!("http://{a}");
    let token = fetch_token(&agent, &base, INITIAL_COOKIE)?; // empty/odd token stops here

    // Full size up front: a growing String leaves unwiped copies behind.
    let b64_len = password.len().div_ceil(3) * 4;
    let mut b64 = Zeroizing::new(String::with_capacity(b64_len));
    STANDARD.encode_string(password.as_bytes(), &mut b64);
    drop(password);
    let cap = 64 + 3 * (user.len() + b64_len + token.len());
    let mut form = Zeroizing::new(String::with_capacity(cap));
    form.push_str("UserName=");
    push_encoded(&mut form, user);
    form.push_str("&PassWord=");
    push_encoded(&mut form, &b64);
    drop(b64);
    form.push_str("&Language=english&x.X_HW_Token=");
    push_encoded(&mut form, &token);

    // One login POST. Never retried.
    let r = send(
        &agent,
        &base,
        "/login.cgi",
        INITIAL_COOKIE,
        Some(form.as_bytes()),
        true,
    )?;
    drop(form);
    // 200 or 302 both fine; judge by cookie and the index page.
    if r.status >= 500 {
        return Err(RouterError::Unexpected);
    }
    let new_cookie = r.cookie.filter(|c| c != INITIAL_COOKIE);
    let cookie = Zeroizing::new(new_cookie.clone().unwrap_or_else(|| INITIAL_COOKIE.into()));
    let mut idx = send(&agent, &base, "/index.asp", &cookie, None, false)?;
    if (300..400).contains(&idx.status) {
        // Not logged in may redirect; `/` is the login page with the try counter.
        idx = send(&agent, &base, "/", &cookie, None, false)?;
    }
    if idx.status != 200 {
        return Err(RouterError::Unexpected);
    }
    if new_cookie.is_some() && !idx.body.contains("txt_Password") {
        return Ok(Session {
            agent,
            base,
            cookie,
        });
    }
    // Login page again: wrong password, or locked.
    match (
        number_after(&idx.body, "var LoginTimes"),
        number_after(&idx.body, "var errloginlockNum"),
    ) {
        (Some(n), Some(max)) if n >= max => Err(RouterError::Locked),
        _ => Err(RouterError::Rejected),
    }
}

/// Only a single-slash path; no scheme, host, control chars, `%`, any `.cgi`, or page that
/// scans, changes settings or may show Wi-Fi passwords.
fn check_path(path: &str) -> Result<(), RouterError> {
    let b = path.as_bytes();
    let bad_char = |c: &u8| c.is_ascii_control() || matches!(c, b' ' | b'\\' | b'%' | b'#');
    let lower = path.to_ascii_lowercase();
    let banned = [".cgi", "neighbo", "wlanbasic", "wlanadv"];
    if b.first() != Some(&b'/')
        || b.get(1) == Some(&b'/')
        || b.iter().any(bad_char)
        || banned.iter().any(|w| lower.contains(w))
    {
        return Err(RouterError::Unexpected);
    }
    Ok(())
}

impl Session {
    fn call(&self, path: &str, post: bool) -> Result<String, RouterError> {
        check_path(path)?;
        let r = send(&self.agent, &self.base, path, &self.cookie, None, post)?;
        if !(200..300).contains(&r.status) {
            return Err(RouterError::Unexpected);
        }
        Ok(r.body)
    }

    pub fn get(&self, path: &str) -> Result<String, RouterError> {
        self.call(path, false)
    }

    pub fn post(&self, path: &str) -> Result<String, RouterError> {
        self.call(path, true)
    }

    /// Assumption: `/logout.cgi` with a fresh token. The cookie is dropped even on failure.
    pub fn logout(self) -> Result<(), RouterError> {
        let token = fetch_token(&self.agent, &self.base, &self.cookie)?;
        let mut form = String::from("x.X_HW_Token=");
        push_encoded(&mut form, &token);
        let r = send(
            &self.agent,
            &self.base,
            "/logout.cgi",
            &self.cookie,
            Some(form.as_bytes()),
            true,
        )?;
        if r.status >= 500 {
            return Err(RouterError::Unexpected);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    #[derive(Clone, Debug)]
    struct Req {
        method: String,
        path: String,
        cookie: String,
        body: String,
    }

    type Log = Arc<Mutex<Vec<Req>>>;

    /// Fake router on 127.0.0.1. `h` returns (status, extra headers, body).
    fn fake<F>(h: F) -> (SocketAddrV4, Log)
    where
        F: Fn(&Req) -> (u16, Vec<String>, String) + Send + 'static,
    {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = match l.local_addr().unwrap() {
            std::net::SocketAddr::V4(a) => a,
            _ => unreachable!(),
        };
        let log: Log = Arc::default();
        let log2 = log.clone();
        std::thread::spawn(move || {
            for mut s in l.incoming().flatten() {
                let mut buf = Vec::new();
                let mut chunk = [0u8; 4096];
                let (head_end, clen) = loop {
                    let n = s.read(&mut chunk).unwrap_or(0);
                    if n == 0 {
                        break (0, 0);
                    }
                    buf.extend_from_slice(&chunk[..n]);
                    if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        let head = String::from_utf8_lossy(&buf[..p]).to_lowercase();
                        let c = head
                            .lines()
                            .find_map(|l| l.strip_prefix("content-length:"))
                            .and_then(|v| v.trim().parse().ok())
                            .unwrap_or(0usize);
                        break (p + 4, c);
                    }
                };
                if head_end == 0 {
                    continue;
                }
                while buf.len() < head_end + clen {
                    let n = s.read(&mut chunk).unwrap_or(0);
                    if n == 0 {
                        break;
                    }
                    buf.extend_from_slice(&chunk[..n]);
                }
                let text = String::from_utf8_lossy(&buf[..head_end]).to_string();
                let mut first = text.lines().next().unwrap().split(' ');
                let req = Req {
                    method: first.next().unwrap().into(),
                    path: first.next().unwrap().into(),
                    cookie: text
                        .lines()
                        .find_map(|l| {
                            l.to_lowercase()
                                .starts_with("cookie:")
                                .then(|| l[7..].trim().to_string())
                        })
                        .unwrap_or_default(),
                    body: String::from_utf8_lossy(&buf[head_end..]).into(),
                };
                log2.lock().unwrap().push(req.clone());
                let (st, hdrs, body) = h(&req);
                let mut out = format!(
                    "HTTP/1.1 {st} X\r\nContent-Length: {}\r\nConnection: close\r\n",
                    body.len()
                );
                for h in hdrs {
                    out.push_str(&format!("{h}\r\n"));
                }
                out.push_str("\r\n");
                let _ = s.write_all(out.as_bytes());
                let _ = s.write_all(body.as_bytes());
            }
        });
        (addr, log)
    }

    const NEW: &str = "Cookie=sid:fakefake1234";

    /// Router that accepts only `PW` (decoded) and answers like the plan says.
    fn router(token: &'static str) -> impl Fn(&Req) -> (u16, Vec<String>, String) {
        move |r| match r.path.as_str() {
            "/asp/GetRandCount.asp" => (200, vec![], token.into()),
            "/login.cgi" => (
                302,
                vec![format!("Set-Cookie: {NEW}; path=/")],
                String::new(),
            ),
            "/index.asp" if r.cookie == NEW => (200, vec![], "<html>home</html>".into()),
            "/index.asp" => (200, vec![], "txt_Password".into()),
            _ => (404, vec![], String::new()),
        }
    }

    fn pct_decode(s: &str) -> Vec<u8> {
        let b = s.as_bytes();
        let mut o = Vec::new();
        let mut i = 0;
        while i < b.len() {
            if b[i] == b'%' {
                o.push(u8::from_str_radix(&s[i + 1..i + 3], 16).unwrap());
                i += 3;
            } else {
                o.push(b[i]);
                i += 1;
            }
        }
        o
    }

    fn field(form: &str, key: &str) -> Vec<u8> {
        let v = form
            .split('&')
            .find_map(|p| p.strip_prefix(&format!("{key}=")))
            .unwrap();
        pct_decode(v)
    }

    fn pw(s: &str) -> Zeroizing<String> {
        Zeroizing::new(s.to_string())
    }

    fn login_posts(log: &Log) -> usize {
        log.lock()
            .unwrap()
            .iter()
            .filter(|r| r.path == "/login.cgi")
            .count()
    }

    #[test]
    fn good_login_order_and_form() {
        let (addr, log) = fake(router("tok123"));
        let s = login(addr, "madeupuser", pw("hunter2")).unwrap();
        let l = log.lock().unwrap();
        let seq: Vec<_> = l
            .iter()
            .map(|r| (r.method.as_str(), r.path.as_str()))
            .collect();
        assert_eq!(
            seq,
            [
                ("POST", "/asp/GetRandCount.asp"),
                ("POST", "/login.cgi"),
                ("GET", "/index.asp")
            ]
        );
        assert_eq!(l[0].cookie, INITIAL_COOKIE);
        assert_eq!(l[1].cookie, INITIAL_COOKIE);
        assert_eq!(l[2].cookie, NEW);
        let form = &l[1].body;
        assert_eq!(field(form, "UserName"), b"madeupuser");
        assert_eq!(
            STANDARD.decode(field(form, "PassWord")).unwrap(),
            b"hunter2"
        );
        assert_eq!(field(form, "Language"), b"english");
        assert_eq!(field(form, "x.X_HW_Token"), b"tok123");
        drop(l);
        assert_eq!(s.get("/index.asp").unwrap(), "<html>home</html>");
    }

    #[test]
    fn special_password_arrives_intact() {
        let (addr, log) = fake(router("tok123"));
        let p = "p+a&s=s %é ü\"'";
        login(addr, "u", pw(p)).unwrap();
        let l = log.lock().unwrap();
        let got = STANDARD.decode(field(&l[1].body, "PassWord")).unwrap();
        assert_eq!(got, p.as_bytes());
    }

    #[test]
    fn bom_and_whitespace_token_trimmed() {
        let (addr, log) = fake(router("\u{feff}\r\n tok123 \r\n"));
        login(addr, "u", pw("x")).unwrap();
        assert_eq!(
            field(&log.lock().unwrap()[1].body, "x.X_HW_Token"),
            b"tok123"
        );
    }

    #[test]
    fn bad_tokens_send_no_login() {
        for t in ["", " \r\n", "\u{feff}", "ab-cd", "a b", "<html>"] {
            let (addr, log) = fake(router(t));
            assert_eq!(
                login(addr, "u", pw("x")).unwrap_err(),
                RouterError::BadToken
            );
            assert_eq!(login_posts(&log), 0, "token {t:?}");
        }
    }

    fn login_page(n: u32) -> String {
        format!("txt_Password var LoginTimes = {n}; var errloginlockNum = 3;")
    }

    #[test]
    fn wrong_password_one_post() {
        let (addr, log) = fake(|r| match r.path.as_str() {
            "/asp/GetRandCount.asp" => (200, vec![], "tok".into()),
            "/login.cgi" => (200, vec![], "<script>fail</script>".into()),
            _ => (200, vec![], login_page(1)),
        });
        assert_eq!(
            login(addr, "u", pw("bad")).unwrap_err(),
            RouterError::Rejected
        );
        assert_eq!(login_posts(&log), 1);
    }

    #[test]
    fn locked() {
        let (addr, log) = fake(|r| match r.path.as_str() {
            "/asp/GetRandCount.asp" => (200, vec![], "tok".into()),
            "/login.cgi" => (200, vec![], String::new()),
            _ => (200, vec![], login_page(3)),
        });
        assert_eq!(
            login(addr, "u", pw("bad")).unwrap_err(),
            RouterError::Locked
        );
        assert_eq!(login_posts(&log), 1);
    }

    #[test]
    fn index_redirect_reads_counter_from_login_page() {
        for (tries, want) in [(1, RouterError::Rejected), (3, RouterError::Locked)] {
            let (addr, log) = fake(move |r| match r.path.as_str() {
                "/asp/GetRandCount.asp" => (200, vec![], "tok".into()),
                "/login.cgi" => (200, vec![], String::new()),
                "/index.asp" => (302, vec!["Location: /".into()], String::new()),
                _ => (
                    200,
                    vec![],
                    format!(
                        "if (LoginTimes) txt_Password var LoginTimes = '{tries}'; var errloginlockNum = '3';"
                    ),
                ),
            });
            assert_eq!(login(addr, "u", pw("bad")).unwrap_err(), want);
            assert_eq!(login_posts(&log), 1);
        }
    }

    #[test]
    fn redirect_to_other_host_not_followed() {
        let (other, other_log) = fake(|_| (200, vec![], "evil".into()));
        let loc = format!("Location: http://{other}/steal");
        let (addr, _) = fake(move |r| match r.path.as_str() {
            "/asp/GetRandCount.asp" => (200, vec![], "tok".into()),
            "/login.cgi" => (302, vec![loc.clone()], String::new()),
            _ => (200, vec![], login_page(1)),
        });
        assert_eq!(
            login(addr, "u", pw("x")).unwrap_err(),
            RouterError::Rejected
        );
        assert!(other_log.lock().unwrap().is_empty());
    }

    #[test]
    fn agent_ignores_proxy_and_redirects() {
        let a = agent();
        let c = a.config();
        assert!(c.proxy().is_none());
        assert_eq!(c.max_redirects(), 0);
        assert!(!c.http_status_as_error());
    }

    #[test]
    fn closed_port_is_unreachable() {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = match l.local_addr().unwrap() {
            std::net::SocketAddr::V4(a) => a,
            _ => unreachable!(),
        };
        drop(l);
        assert_eq!(
            login(addr, "u", pw("x")).unwrap_err(),
            RouterError::Unreachable
        );
    }

    #[test]
    fn non_private_address_refused_before_connect() {
        let a: SocketAddrV4 = "8.8.8.8:80".parse().unwrap();
        assert_eq!(login(a, "u", pw("x")).unwrap_err(), RouterError::BadAddress);
    }

    #[test]
    fn oversized_body_is_error() {
        let (addr, _) = fake(|r| match r.path.as_str() {
            "/big" => (200, vec![], "a".repeat(BODY_CAP as usize + 1)),
            other => router("tok")(&Req {
                path: other.into(),
                ..r.clone()
            }),
        });
        let s = login(addr, "u", pw("x")).unwrap();
        assert_eq!(s.get("/big").unwrap_err(), RouterError::Unexpected);
    }

    #[test]
    fn debug_and_display_hide_secrets() {
        let secret = "zzSecretPw9";
        let (addr, _) = fake(router("tok123"));
        let s = login(addr, "u", pw(secret)).unwrap();
        let dbg = format!("{s:?}");
        assert!(!dbg.contains("fakefake1234") && !dbg.contains(secret));
        for e in [
            RouterError::BadAddress,
            RouterError::Unreachable,
            RouterError::BadToken,
            RouterError::Rejected,
            RouterError::Locked,
            RouterError::Unexpected,
        ] {
            let t = format!("{e} {e:?}");
            assert!(!t.contains(secret) && !t.contains("fakefake1234"));
        }
    }

    #[test]
    fn session_paths_checked() {
        let (addr, log) = fake(router("tok"));
        let s = login(addr, "u", pw("x")).unwrap();
        let before = log.lock().unwrap().len();
        for p in [
            "index.asp",
            "//evil.example/x",
            "http://evil.example/",
            "",
            "/a\r\nHost: x",
            "/a b",
            "/x.cgi",
            "/login.cgi",
            "/logout.cgi",
            "/html/amp/wlaninfo/getneighbourAPinfo.asp",
            "/html/amp/common/WlanGetCasApNeighborinfo.asp",
            "/html/amp/wlanbasic/WlanBasic.asp?2G",
            "/html/amp/wlanadv/WlanAdvance.asp?5G",
            "/del.CGI?x",
            "/a.c%67i",
            "/\\evil",
        ] {
            assert!(s.get(p).is_err() && s.post(p).is_err(), "{p:?}");
        }
        assert_eq!(log.lock().unwrap().len(), before);
        assert!(check_path("/html/amp/wlaninfo/wlaninfo.asp").is_ok());
    }

    #[test]
    fn logout_posts_fresh_token() {
        let (addr, log) = fake(router("tok123"));
        let s = login(addr, "u", pw("x")).unwrap();
        s.logout().unwrap();
        let l = log.lock().unwrap();
        let n = l.len();
        assert_eq!(l[n - 2].path, "/asp/GetRandCount.asp");
        assert_eq!(l[n - 1].path, "/logout.cgi");
        assert_eq!(l[n - 1].cookie, NEW);
        assert_eq!(field(&l[n - 1].body, "x.X_HW_Token"), b"tok123");
    }

    #[test]
    fn parse_address_cases() {
        let ok = |s: &str, ip: [u8; 4], port| {
            assert_eq!(
                parse_address(s),
                Some(SocketAddrV4::new(ip.into(), port)),
                "{s}"
            )
        };
        ok("192.168.0.1", [192, 168, 0, 1], 80);
        ok("10.0.0.1:8080", [10, 0, 0, 1], 8080);
        ok("http://172.16.0.1/", [172, 16, 0, 1], 80);
        ok("169.254.1.1", [169, 254, 1, 1], 80);
        for bad in [
            "8.8.8.8",
            "example.com",
            "172.32.0.1",
            "",
            "192.168.0.1:0",
            "192.168.0.1:x",
            "https://192.168.0.1",
        ] {
            assert_eq!(parse_address(bad), None, "{bad}");
        }
    }
}
