//! The owner's page: served by the binary on loopback, token-gated. Every act
//! on it runs the code its command runs, and answers with the lines the
//! command prints (per "Does the ui render what the commands print?",
//! a9e9e370 A).
mod page;
mod words;

use crate::actions;
use crate::commands::show::Records;
use crate::msg::{self, Actor};
use crate::out::{self, Line};
use crate::repo;
use crate::rules::Command;
use serde_json::Value;
use std::collections::HashMap;
use std::path::Path;
use tiny_http::{Header, Method, Request, Response, Server};

pub fn run(port: u16) -> i32 {
    if !repo::owner_authorized() {
        out::eprint_stop(
            Command::Serve,
            &msg::owner_refusal("serve", &["--port", &port.to_string()]),
        );
        return 2;
    }

    let root = match repo::find_root() {
        Some(r) => r,
        None => {
            out::eprint_stop(
                Command::Serve,
                &msg::not_a_repo("serve", &["--port", &port.to_string()], Actor::Owner),
            );
            return 1;
        }
    };

    if super::refused_in_satellite(
        &root,
        Command::Serve,
        &["--port", &port.to_string()],
        Actor::Owner,
    ) {
        return 1;
    }

    let server = match Server::http(("127.0.0.1", port)) {
        Ok(s) => s,
        Err(e) => {
            out::eprint(&out::stop(Command::Serve, &msg::bind_failed(port, e)));
            return 1;
        }
    };

    let bound_port = server
        .server_addr()
        .to_ip()
        .map(|a| a.port())
        .unwrap_or(port);

    let token = format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    );

    // Per "What does the ui require before an owner act?": the token,
    // printed once per start.
    out::print(&[Line::Record {
        depth: 0,
        text: format!("open: http://127.0.0.1:{}/?t={}", bound_port, token),
    }]);

    for request in server.incoming_requests() {
        handle(request, &root, &token);
    }

    0
}

// --- request handling -----------------------------------------------------

/// The header an act carries the token in, beside the cookie: a page of
/// another site can send neither.
const TOKEN_HEADER: &str = "X-Adr-Token";

/// The most of a request's body the server reads: an act of the page is a few
/// hundred bytes.
const BODY_LIMIT: u64 = 64 * 1024;

/// The page: written from `ui/` by `npm run build`, and held in the binary.
const INDEX: &str = include_str!("../../../assets/page/index.html");
const SCRIPT: &str = include_str!("../../../assets/page/app.js");
const STYLE: &str = include_str!("../../../assets/page/app.css");

/// What the page may load and run: its own script and its own style, and no
/// word to another host. Its components write style attributes, so a style
/// written in the page is let through; a script never is.
const POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; \
     font-src data:; img-src 'self' data:; connect-src 'self'; base-uri 'none'; form-action 'none'; \
     frame-ancestors 'none'";

enum Reply {
    Text(u16, String),
    /// A part of the page, with its content type.
    Page(&'static str, &'static str),
    Json(String),
    /// To a path, with the cookie set.
    Redirect(String, String),
    Status(u16),
}

fn handle(mut request: Request, root: &Path, token: &str) {
    let method = request.method().clone();
    let raw_url = request.url().to_string();
    let (path, query_string) = split_path_query(&raw_url);
    let query = parse_query(&query_string);

    if path == "/favicon.ico" {
        send(request, Reply::Status(204));
        return;
    }

    let cookie_token = cookie_value(request.headers(), "adr_t");

    // GET with a matching `?t=` token: set the cookie and redirect to the
    // same path with `t` stripped out of the query string.
    if method == Method::Get {
        if let Some(t) = query.get("t") {
            if token_eq(t, token) {
                let dest = strip_query_key(&path, &query_string, "t");
                send(request, Reply::Redirect(dest, cookie_header_value(token)));
                return;
            }
        }
    }

    // The cookie first: a request without it is refused before a byte of
    // its body is read.
    let cookie_ok = cookie_token.as_deref().is_some_and(|c| token_eq(c, token));
    if !cookie_ok {
        send(request, Reply::Text(403, msg::link_not_valid()));
        return;
    }
    let body = if method == Method::Post {
        let sent = request
            .headers()
            .iter()
            .find(|h| h.field.equiv(TOKEN_HEADER))
            .is_some_and(|h| token_eq(h.value.as_str(), token));
        if !sent {
            send(request, Reply::Text(403, msg::link_not_valid()));
            return;
        }
        if request.body_length().is_some_and(|n| n as u64 > BODY_LIMIT) {
            send(request, Reply::Status(413));
            return;
        }
        let mut s = String::new();
        let _ = std::io::Read::read_to_string(
            &mut std::io::Read::take(request.as_reader(), BODY_LIMIT),
            &mut s,
        );
        s
    } else {
        String::new()
    };
    let act: Value = match method {
        Method::Post => match serde_json::from_str(&body) {
            Ok(v) => v,
            Err(_) => {
                send(request, Reply::Status(400));
                return;
            }
        },
        _ => Value::Null,
    };

    let reply = match (method, path.as_str()) {
        (Method::Get, "/api/record") => {
            json(&page::page(&Records::load(root.to_path_buf()), token))
        }
        (Method::Get, "/api/show") => json(&page::search(
            &Records::load(root.to_path_buf()),
            query.get("q").map_or("", String::as_str),
        )),
        (Method::Post, "/api/approve") => done(root, &handle_approve(root, &act)),
        (Method::Post, "/api/answer") => done(root, &handle_answer(root, &act)),
        (Method::Post, "/api/ban") => done(root, &handle_ban(root, &act)),
        (Method::Post, "/api/unban") => done(root, &handle_unban(root, &act)),
        (Method::Get, "/app.js") => Reply::Page("text/javascript; charset=utf-8", SCRIPT),
        (Method::Get, "/app.css") => Reply::Page("text/css; charset=utf-8", STYLE),
        // Every other address is one of the page's own: it reads it itself.
        (Method::Get, path) if !path.starts_with("/api/") => {
            Reply::Page("text/html; charset=utf-8", INDEX)
        }
        _ => Reply::Status(404),
    };

    send(request, reply);
}

/// The lines of an act, read against the records it left.
fn done(root: &Path, lines: &[Line]) -> Reply {
    json(&page::done(&Records::load(root.to_path_buf()), lines))
}

fn json(value: &impl serde::Serialize) -> Reply {
    Reply::Json(serde_json::to_string(value).expect("the page's types hold no map of other keys"))
}

fn send(request: Request, reply: Reply) {
    match reply {
        Reply::Text(code, body) => {
            let resp = Response::from_string(body)
                .with_status_code(code)
                .with_header(header("Content-Type", "text/plain; charset=utf-8"));
            let _ = request.respond(resp);
        }
        Reply::Page(kind, body) => {
            let resp = Response::from_string(body)
                .with_header(header("Content-Type", kind))
                .with_header(header("Content-Security-Policy", POLICY))
                .with_header(header("Cache-Control", "no-store"));
            let _ = request.respond(resp);
        }
        Reply::Json(body) => {
            let resp = Response::from_string(body)
                .with_header(header("Content-Type", "application/json; charset=utf-8"))
                .with_header(header("Cache-Control", "no-store"));
            let _ = request.respond(resp);
        }
        Reply::Redirect(location, cookie) => {
            let resp = Response::empty(302)
                .with_header(header("Location", &location))
                .with_header(header("Set-Cookie", &cookie));
            let _ = request.respond(resp);
        }
        Reply::Status(code) => {
            let _ = request.respond(Response::empty(code));
        }
    }
}

fn cookie_header_value(token: &str) -> String {
    format!("adr_t={}; HttpOnly; SameSite=Strict; Path=/", token)
}

fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name.as_bytes(), value.as_bytes()).expect("valid header")
}

// --- actions ---------------------------------------------------------------

/// The lines an act prints: one per event it wrote, or the findings that
/// stopped it, as the terminal prints them.
fn act_lines(result: Result<actions::Outcome, actions::Stops>) -> Vec<Line> {
    match result {
        Ok(o) => o
            .events
            .into_iter()
            .map(Line::Event)
            .chain(o.input_findings)
            .collect(),
        Err(e) => e,
    }
}

/// The text an act carries under `key`; empty when it carries none.
fn field<'a>(act: &'a Value, key: &str) -> &'a str {
    act[key].as_str().unwrap_or_default()
}

fn handle_approve(root: &Path, act: &Value) -> Vec<Line> {
    // The one entry of the terms file a control approves (da0dc8b1).
    let entry = Some(field(act, "entry")).filter(|e| !e.is_empty());
    act_lines(actions::do_approve(
        root,
        &root.join(field(act, "file")),
        entry,
    ))
}

fn handle_answer(root: &Path, act: &Value) -> Vec<Line> {
    let id = field(act, "id");
    // Per "Does an answer carry the version of the question the owner
    // read?": the version the page showed. A missing one never matches a
    // question's and is refused as a stale one is.
    let version = field(act, "version");
    let answer = field(act, "answer").trim();

    // An answer is a letter, or `refuse`, as the command takes it.
    if answer == "refuse" {
        return act_lines(actions::do_refuse(root, id, version));
    }
    match actions::parse_letter(answer) {
        Some(letter) => act_lines(actions::do_answer(root, id, version, letter)),
        None if answer.is_empty() => {
            out::stop(Command::Answer, &msg::missing_answer_selection(id, version))
        }
        None => out::stop(
            Command::Answer,
            &msg::invalid_letter(answer, &format!("{}@{}", id, version)),
        ),
    }
}

fn handle_ban(root: &Path, act: &Value) -> Vec<Line> {
    let under = match field(act, "term") {
        "" => Ok(None),
        name => actions::ban_term(root, name).map(Some),
    };
    act_lines(under.and_then(|under| actions::do_ban(root, field(act, "phrases"), under.as_ref())))
}

fn handle_unban(root: &Path, act: &Value) -> Vec<Line> {
    act_lines(actions::do_unban_picked(root, field(act, "hash")))
}

// --- small hand-rolled parsers/encoders (no extra crates) ---------------

fn split_path_query(url: &str) -> (String, String) {
    match url.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (url.to_string(), String::new()),
    }
}

fn strip_query_key(path: &str, query: &str, key: &str) -> String {
    let kept: Vec<&str> = query
        .split('&')
        .filter(|p| {
            if p.is_empty() {
                return false;
            }
            let k = p.split('=').next().unwrap_or("");
            percent_decode(k) != key
        })
        .collect();
    if kept.is_empty() {
        path.to_string()
    } else {
        format!("{}?{}", path, kept.join("&"))
    }
}

fn parse_query(s: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    if s.is_empty() {
        return map;
    }
    for pair in s.split('&') {
        if pair.is_empty() {
            continue;
        }
        let mut it = pair.splitn(2, '=');
        let k = it.next().unwrap_or("");
        let v = it.next().unwrap_or("");
        map.insert(percent_decode(k), percent_decode(v));
    }
    map
}

/// Constant-time equality for the owner token: every byte is compared
/// regardless of where the first mismatch is, so response time does not
/// leak how many leading bytes a guess got right.
fn token_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut diff: u8 = 0;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len()
                && bytes[i + 1].is_ascii_hexdigit()
                && bytes[i + 2].is_ascii_hexdigit() =>
            {
                let hi = (bytes[i + 1] as char).to_digit(16).unwrap_or(0) as u8;
                let lo = (bytes[i + 2] as char).to_digit(16).unwrap_or(0) as u8;
                out.push(hi * 16 + lo);
                i += 3;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

fn cookie_value(headers: &[Header], name: &str) -> Option<String> {
    for h in headers {
        if h.field.equiv("Cookie") {
            let val = h.value.as_str().to_string();
            for part in val.split(';') {
                let part = part.trim();
                if let Some((k, v)) = part.split_once('=') {
                    if k == name {
                        return Some(v.to_string());
                    }
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{percent_decode, token_eq};

    #[test]
    fn percent_decode_never_slices_inside_a_multibyte_char() {
        // "%" directly followed by a three-byte character: the old code
        // sliced the &str at byte 3, inside the character, and panicked.
        assert_eq!(percent_decode("%€"), "%€");
        assert_eq!(percent_decode("a%2Fb+c"), "a/b c");
        assert_eq!(percent_decode("%zz"), "%zz");
        assert_eq!(percent_decode("%2"), "%2");
    }

    #[test]
    fn token_eq_compares_whole_strings() {
        assert!(token_eq("abc", "abc"));
        assert!(!token_eq("abc", "abd"));
        assert!(!token_eq("abc", "ab"));
        assert!(!token_eq("", "a"));
    }
}
