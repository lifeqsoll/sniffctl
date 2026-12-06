use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct PacketEvent {
    #[serde(rename = "type")]
    pub event_type: String,
    pub version: u16,
    pub session_id: String,
    pub seq: u64,
    pub timestamp: String,
    pub wire_len: u32,
    pub captured_len: u32,
    pub link_type: u32,
    pub source: String,
    pub parse_status: String,

    pub interface: Option<String>,
    pub src_ip: Option<String>,
    pub dst_ip: Option<String>,
    pub src_port: Option<u16>,
    pub dst_port: Option<u16>,
    pub network: Option<String>,
    pub transport: Option<String>,
    pub application: Option<String>,
    pub tcp_flags: Option<u16>,
}
