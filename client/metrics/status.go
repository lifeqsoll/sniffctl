package metrics

import (
	"fmt"
	"netscope/client/model"
)

type Stats struct {
	TotalPackets uint64
	TotalBytes   uint64
}

func (s *Stats) Add(event model.PacketEvent) {
	s.TotalPackets += 1
	s.TotalBytes += uint64(event.WireLen)
}

func (s *Stats) Print() {
	var AvgSize float64
	if s.TotalPackets > 0 {
		AvgSize = float64(s.TotalBytes) / float64(s.TotalPackets)
	}
	fmt.Printf("%d - TotalPackets\n%d - TotalBytes\n%.2f - AvgSize\n", s.TotalPackets, s.TotalBytes, AvgSize)

}
