use std::fmt;

#[derive(Debug)]
pub enum Error {
    Msg(String),
    Io(std::io::Error),
    Json(serde_json::Error),
    Toml(String),
    Http(u16, serde_json::Value),
    Auth(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Msg(s) => write!(f, "{s}"),
            Error::Io(e) => write!(f, "{e}"),
            Error::Json(e) => write!(f, "json: {e}"),
            Error::Toml(s) => write!(f, "toml: {s}"),
            Error::Http(code, body) => write!(f, "upstream {code}: {body}"),
            Error::Auth(s) => write!(f, "auth: {s}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Json(e)
    }
}

impl From<String> for Error {
    fn from(s: String) -> Self {
        Error::Msg(s)
    }
}

impl From<&str> for Error {
    fn from(s: &str) -> Self {
        Error::Msg(s.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;

/// macOS denies apps without Local Network permission any TCP connect to LAN
/// hosts, surfacing as EHOSTUNREACH ("No route to host", os error 65) instead
/// of a timeout — indistinguishable from a genuine routing failure. When a
/// formatted transport error carries that signature, point at the actual fix.
pub fn with_connect_hint(msg: String) -> String {
    if msg.contains("os error 65") && msg.contains("No route to host") {
        return format!(
            "{msg} — if the host is on your LAN (e.g. 192.168.x.x), this is usually \
             macOS Local Network permission: allow Spock in System Settings → \
             Privacy & Security → Local Network, then restart Spock"
        );
    }
    msg
}

pub fn anthropic_error(status: u16, err_type: &str, message: &str) -> (u16, serde_json::Value) {
    (
        status,
        serde_json::json!({
            "type": "error",
            "error": {
                "type": err_type,
                "message": message,
            }
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connect_hint_appends_on_ehostunreach() {
        let raw = "http://10.0.0.15:8080/v1/models: Connection Failed: \
                   Connect error: No route to host (os error 65)"
            .to_string();
        let hinted = with_connect_hint(raw);
        assert!(hinted.contains("Local Network"));
        assert!(hinted.starts_with("http://"));
    }

    #[test]
    fn connect_hint_passes_other_errors_through() {
        let raw = "Connection Failed: Connect error: Connection refused (os error 61)".to_string();
        assert_eq!(with_connect_hint(raw.clone()), raw);
        let dns = "dns error: failed to lookup host".to_string();
        assert_eq!(with_connect_hint(dns.clone()), dns);
    }
}
