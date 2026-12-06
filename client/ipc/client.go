package ipc

import (
	"bufio"
	"encoding/json"
	"fmt"
	"io"
	"net"
	"netscope/client/metrics"
	"netscope/client/model"
)

func ReadEvents(r io.Reader, stats *metrics.Stats) error {
	scanner := bufio.NewScanner(r)
	buf := make([]byte, 0, 16384)
	scanner.Buffer(buf, 16384)
	for scanner.Scan() {
		var event model.PacketEvent
		err := json.Unmarshal(scanner.Bytes(), &event)
		if err != nil {
			fmt.Println(err)
			continue
		}
		stats.Add(event)
		stats.Print()
	}
	return scanner.Err()
}

func ListenUnixSocket(Socket string, stats *metrics.Stats) error {
	connection, err := net.Dial("unix", Socket)
	if err != nil {
		return err
	}
	defer connection.Close()
	return ReadEvents(connection, stats)
}
