use thiserror::Error;

#[derive(Debug, Error)]
pub enum DaemonError {
    #[error("PCAP error: {0}")]
    Pcap(#[from] pcap::Error),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Invalid timestamp: {0}")]
    InvalidTimestamp(String),

    #[error("Invalid link type: {0}")]
    InvalidLinkType(i32),

    #[error("Configuration error: {0}")]
    Config(String),
}
