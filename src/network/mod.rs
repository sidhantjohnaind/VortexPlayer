#![allow(dead_code)]

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum NetworkProtocol {
    Smb,
    WebDav,
    Ftp,
    Dlna,
    UncShare,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkServer {
    pub name: String,
    pub protocol: NetworkProtocol,
    pub host: String,
    pub port: u16,
    pub share_path: String,
    pub username: Option<String>,
    pub password: Option<String>,
}

impl NetworkServer {
    fn enc(s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        for b in s.bytes() {
            match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
                _ => out.push_str(&format!("%{:02X}", b)),
            }
        }
        out
    }

    pub fn build_url(&self) -> String {
        match self.protocol {
            NetworkProtocol::Smb => {
                if let (Some(u), Some(p)) = (&self.username, &self.password) {
                    format!("smb://{}:{}@{}:{}/{}", Self::enc(u), Self::enc(p), self.host, self.port, self.share_path.trim_start_matches('/'))
                } else {
                    format!("smb://{}:{}/{}", self.host, self.port, self.share_path.trim_start_matches('/'))
                }
            }
            NetworkProtocol::WebDav => {
                if let (Some(u), Some(p)) = (&self.username, &self.password) {
                    format!("http://{}:{}@{}:{}/{}", Self::enc(u), Self::enc(p), self.host, self.port, self.share_path.trim_start_matches('/'))
                } else {
                    format!("http://{}:{}/{}", self.host, self.port, self.share_path.trim_start_matches('/'))
                }
            }
            NetworkProtocol::Ftp => {
                if let (Some(u), Some(p)) = (&self.username, &self.password) {
                    format!("ftp://{}:{}@{}:{}/{}", Self::enc(u), Self::enc(p), self.host, self.port, self.share_path.trim_start_matches('/'))
                } else {
                    format!("ftp://{}:{}/{}", self.host, self.port, self.share_path.trim_start_matches('/'))
                }
            }
            NetworkProtocol::Dlna | NetworkProtocol::UncShare => {
                format!("\\\\{}\\{}", self.host, self.share_path.trim_matches('/'))
            }
        }
    }
}
