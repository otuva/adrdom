//! The messages of `serve`.

use super::*;

// --- serve/mod.rs ------------------------------------------------------

pub fn bind_failed(port: u16, e: impl Display) -> String {
    refuse(
        format!("failed to bind 127.0.0.1:{}: {}", port, e),
        Next::owner_runs(Cmd::adr("serve --port").then("<port>")),
    )
}

pub fn missing_answer_selection(id: &str, version: &str) -> String {
    refuse(
        "missing answer selection".to_string(),
        crate::moves::clause(MoveKind::Answer {
            id: id.to_string(),
            version: version.to_string(),
            entry: None,
        }),
    )
}

/// What a request without the page's cookie reads.
pub fn link_not_valid() -> String {
    "This link is not valid. adr serve prints a new link every time it starts: open the one it printed last.".to_string()
}
