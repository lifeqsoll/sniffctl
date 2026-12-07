use crate::error::DaemonError;
use crate::model::packet::PacketEvent;
use chrono::{DateTime, SecondsFormat};
use pcap::{Capture, Error as PcapError};

pub fn read_pcap(path: &str) -> Result<(), DaemonError> {
    let mut capture = Capture::from_file(path)?;
    let mut packet_count: u64 = 0;
    let mut total_wire_bytes: u64 = 0;
    let mut total_captured_bytes: u64 = 0;

    let raw_link_type = capture.get_datalink().0;
    let link_type =
        u32::try_from(raw_link_type).map_err(|_| DaemonError::InvalidLinkType(raw_link_type))?;

    let session_id = String::from("test-session-001");

    loop {
        match capture.next_packet() {
            Ok(packet) => {
                packet_count += 1;
                let header = packet.header;
                total_wire_bytes += header.len as u64;
                total_captured_bytes += header.caplen as u64;

                let nsecs = u32::try_from(header.ts.tv_usec)
                    .ok()
                    .filter(|&us| us < 1_000_000)
                    .and_then(|us| us.checked_mul(1000))
                    .ok_or_else(|| {
                        DaemonError::InvalidTimestamp(format!(
                            "Invalid tv_usec ({}) on packet #{}",
                            header.ts.tv_usec, packet_count
                        ))
                    })?;

                let dt = DateTime::from_timestamp(header.ts.tv_sec, nsecs).ok_or_else(|| {
                    DaemonError::InvalidTimestamp(format!(
                        "Invalid timestamp on packet #{}",
                        packet_count
                    ))
                })?;

                let timestamp = dt.to_rfc3339_opts(SecondsFormat::Micros, true);

                let event = PacketEvent {
                    event_type: String::from("packet"),
                    version: 1,
                    session_id: session_id.clone(),
                    seq: packet_count,
                    timestamp,
                    wire_len: header.len,
                    captured_len: header.caplen,
                    link_type,
                    source: String::from("pcap"),
                    parse_status: String::from("unparsed"),

                    interface: None,
                    src_ip: None,
                    dst_ip: None,
                    src_port: None,
                    dst_port: None,
                    network: None,
                    transport: None,
                    application: None,
                    tcp_flags: None,
                };

                let json = serde_json::to_string(&event)?;
                println!("{}", json);
            }
            Err(PcapError::NoMorePackets) => {
                break;
            }
            Err(e) => {
                return Err(e.into());
            }
        }
    }

    eprintln!("Total packets read: {}", packet_count);
    eprintln!("Total wire bytes: {}", total_wire_bytes);
    eprintln!("Total captured bytes: {}", total_captured_bytes);
    Ok(())
}
