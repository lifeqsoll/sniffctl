package model

type PacketEvent struct {
	DataType      string  `json:"type"`
	Version       uint16  `json:"version"`
	SessionId     string  `json:"session_id"`
	Seq           uint64  `json:"seq"`
	Timestamp     string  `json:"timestamp"`
	WireLen       uint32  `json:"wire_len"`
	CapturedLen   uint32  `json:"captured_len"`
	LinkType      uint32  `json:"link_type"`
	Source        string  `json:"source"`
	ParseStatus   string  `json:"parse_status"`
	DataInterface *string `json:"interface"`
	SrcIp         *string `json:"src_ip"`
	DstIp         *string `json:"dst_ip"`
	SrcPort       *uint16 `json:"src_port"`
	DstPort       *uint16 `json:"dst_port"`
	Network       *string `json:"network"`
	Transport     *string `json:"transport"`
	Application   *string `json:"application"`
	TcpFlags      *uint16 `json:"tcp_flags"`
}
