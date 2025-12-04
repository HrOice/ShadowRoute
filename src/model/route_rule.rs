use serde::{Deserialize, Serialize};

///
/// origin_url_pattern 匹配到后拼装target转发
///
///
#[derive(Serialize, Deserialize)]
pub(crate) struct RouteRule {
    pub name: String,
    pub origin_url_pattern: String,
    pub original_host: String,
    pub original_port: u16,
    pub forward_host: String,
    pub forward_port: u16,
    pub open: bool,
}

impl RouteRule {
    pub fn match_host(&self, host: &str, port: u16) -> bool {
        host == self.original_host && port == self.original_port
    }
}

