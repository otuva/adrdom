//! A running `adr serve` and the requests a browser makes of it.
use super::*;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

/// A running `adr serve`, killed when it goes out of scope, so a test that
/// fails leaves no server behind.
pub struct Served {
    child: Child,
    pub port: u16,
    pub token: String,
}

impl Drop for Served {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub struct Response {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl Response {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

impl Served {
    /// `adr serve` in `dir` on a free port, past the owner's gate as
    /// `adr_owner` is. Reads the one line it prints,
    /// `open: http://127.0.0.1:<port>/?t=<token>`.
    pub fn start(dir: &Path) -> Served {
        let mut child = scrubbed(Command::new(adr_bin()))
            .current_dir(dir)
            .args(["serve", "--port", "0"])
            .env_remove("CLAUDECODE")
            .env("ADR_OWNER_BYPASS", "1")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("adr serve should spawn");
        let mut line = String::new();
        BufReader::new(child.stdout.as_mut().unwrap())
            .read_line(&mut line)
            .unwrap();
        let (port, token) = line
            .trim()
            .strip_prefix("open: http://127.0.0.1:")
            .and_then(|rest| rest.split_once("/?t="))
            .unwrap_or_else(|| panic!("unexpected open line: {:?}", line));
        Served {
            port: port.parse().unwrap(),
            token: token.to_string(),
            child,
        }
    }

    /// The cookie the browser holds once it opened the printed link.
    pub fn cookie(&self) -> String {
        format!("adr_t={}", self.token)
    }

    /// One request: `method` and `path`, the `headers` given and no other
    /// but the host's, and the body.
    pub fn request(
        &self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &str,
    ) -> Response {
        let mut stream = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(30)))
            .unwrap();
        let mut req = format!("{method} {path} HTTP/1.0\r\nHost: 127.0.0.1\r\n");
        for (k, v) in headers {
            req.push_str(&format!("{k}: {v}\r\n"));
        }
        req.push_str(&format!("Content-Length: {}\r\n\r\n{body}", body.len()));
        stream.write_all(req.as_bytes()).unwrap();
        let mut raw = Vec::new();
        stream.read_to_end(&mut raw).unwrap();
        let raw = String::from_utf8_lossy(&raw);
        let (head, body) = raw.split_once("\r\n\r\n").unwrap_or((&raw, ""));
        let mut lines = head.lines();
        Response {
            status: lines
                .next()
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|s| s.parse().ok())
                .unwrap_or(0),
            headers: lines
                .filter_map(|l| l.split_once(':'))
                .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
                .collect(),
            body: body.to_string(),
        }
    }

    /// `path` as the page gets it, with the cookie.
    pub fn get(&self, path: &str) -> Response {
        self.request("GET", path, &[("Cookie", &self.cookie())], "")
    }

    /// The act at `path` with the fields given, as the page makes it: the
    /// cookie, and the token in its header.
    pub fn act(&self, path: &str, fields: serde_json::Value) -> Act {
        let resp = self.request(
            "POST",
            path,
            &[("Cookie", &self.cookie()), ("X-Adr-Token", &self.token)],
            &fields.to_string(),
        );
        assert_eq!(resp.status, 200, "{}", resp.body);
        let v: serde_json::Value = serde_json::from_str(&resp.body).unwrap();
        Act {
            wrote: v["wrote"].as_bool().unwrap(),
            lines: v["lines"]
                .as_array()
                .unwrap()
                .iter()
                .map(|l| l["text"].as_str().unwrap().to_string())
                .collect(),
        }
    }
}

/// What an act answered: whether it wrote, and the lines its command prints.
pub struct Act {
    pub wrote: bool,
    pub lines: Vec<String>,
}
