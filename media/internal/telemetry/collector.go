package telemetry

import (
	"bufio"
	"fmt"
	"os"
	"runtime"
	"strconv"
	"strings"
	"sync/atomic"
	"time"
)

// NodeSnapshot represents the live capacity and media quality telemetry exposed by a Media Node.
type NodeSnapshot struct {
	NodeID             string  `json:"node_id"`
	Region             string  `json:"region"`
	WSURL              string  `json:"ws_url"`
	APIURL             string  `json:"api_url"`
	NICCapacityBps     int64   `json:"nic_capacity_bps"`
	MemoryTotalBytes   int64   `json:"memory_total_bytes"`
	CPUCores           int     `json:"cpu_cores"`
	CPUUtilizationPct  float64 `json:"cpu_utilization_pct"`
	MemoryUsedBytes    int64   `json:"memory_used_bytes"`
	NetworkIngressBps  int64   `json:"network_ingress_bps"`
	NetworkEgressBps   int64   `json:"network_egress_bps"`
	ActiveRooms        int     `json:"active_rooms"`
	ActiveParticipants int     `json:"active_participants"`
	PublishedTracks    int     `json:"published_tracks"`
	SubscribedTracks   int     `json:"subscribed_tracks"`
	PacketLossPct      float64 `json:"packet_loss_pct"`
	JitterMs           float64 `json:"jitter_ms"`
	MediaLatencyMs     float64 `json:"media_latency_ms"`
	HealthStatus       string  `json:"health_status"`
}

// MediaStatsProvider supplies LiveKit SFU room, track, and RTCP quality counters.
type MediaStatsProvider interface {
	FetchMediaStats() (rooms int, participants int, published int, subscribed int, lossPct float64, jitterMs float64, latencyMs float64)
}

// StaticMediaStats is a safe fallback when LiveKit metrics polling is unconfigured.
type StaticMediaStats struct{}

func (StaticMediaStats) FetchMediaStats() (int, int, int, int, float64, float64, float64) {
	return 0, 0, 0, 0, 0.0, 0.0, 0.0
}

// Collector gathers Linux/host CPU, RAM, NIC bandwidth, and LiveKit media stats.
type Collector struct {
	nodeID         string
	region         string
	wsURL          string
	apiURL         string
	nicCapacityBps int64
	iface          string
	draining       atomic.Bool
	statsProvider  MediaStatsProvider

	lastNetSampleAt time.Time
	lastRxBytes     uint64
	lastTxBytes     uint64
}

func NewCollector(nodeID, region, wsURL, apiURL, iface string, nicCapacityBps int64, provider MediaStatsProvider) *Collector {
	if provider == nil {
		provider = StaticMediaStats{}
	}
	return &Collector{
		nodeID:         nodeID,
		region:         region,
		wsURL:          wsURL,
		apiURL:         apiURL,
		nicCapacityBps: nicCapacityBps,
		iface:          iface,
		statsProvider:  provider,
	}
}

func (c *Collector) SetDraining(drain bool) {
	c.draining.Store(drain)
}

func (c *Collector) IsDraining() bool {
	return c.draining.Load()
}

func (c *Collector) Sample() NodeSnapshot {
	memTotal, memUsed := readMemoryBytes()
	rxRate, txRate := c.sampleNICRates()
	rooms, participants, pubTracks, subTracks, lossPct, jitterMs, latencyMs := c.statsProvider.FetchMediaStats()

	status := "healthy"
	if c.draining.Load() {
		status = "draining"
	} else if lossPct > 2.0 || jitterMs > 30.0 {
		status = "degraded"
	}

	return NodeSnapshot{
		NodeID:             c.nodeID,
		Region:             c.region,
		WSURL:              c.wsURL,
		APIURL:             c.apiURL,
		NICCapacityBps:     c.nicCapacityBps,
		MemoryTotalBytes:   memTotal,
		CPUCores:           runtime.NumCPU(),
		CPUUtilizationPct:  readCPUUsageEstimate(),
		MemoryUsedBytes:    memUsed,
		NetworkIngressBps:  rxRate,
		NetworkEgressBps:   txRate,
		ActiveRooms:        rooms,
		ActiveParticipants: participants,
		PublishedTracks:    pubTracks,
		SubscribedTracks:   subTracks,
		PacketLossPct:      lossPct,
		JitterMs:           jitterMs,
		MediaLatencyMs:     latencyMs,
		HealthStatus:       status,
	}
}

func (c *Collector) FormatPrometheus(s NodeSnapshot) string {
	healthyVal := 0
	if s.HealthStatus == "healthy" {
		healthyVal = 1
	}
	return fmt.Sprintf(
		"# HELP roomly_media_node_healthy Whether node is healthy (1) or draining/degraded (0)\n"+
			"# TYPE roomly_media_node_healthy gauge\n"+
			"roomly_media_node_healthy{node_id=%q,region=%q} %d\n"+
			"# HELP roomly_media_node_cpu_pct Host CPU utilization percent\n"+
			"# TYPE roomly_media_node_cpu_pct gauge\n"+
			"roomly_media_node_cpu_pct{node_id=%q} %.2f\n"+
			"# HELP roomly_media_node_egress_bps Current NIC egress bits per second\n"+
			"# TYPE roomly_media_node_egress_bps gauge\n"+
			"roomly_media_node_egress_bps{node_id=%q} %d\n"+
			"# HELP roomly_media_node_nic_capacity_bps Configured NIC capacity bits per second\n"+
			"# TYPE roomly_media_node_nic_capacity_bps gauge\n"+
			"roomly_media_node_nic_capacity_bps{node_id=%q} %d\n"+
			"# HELP roomly_media_node_active_rooms Active LiveKit rooms on node\n"+
			"# TYPE roomly_media_node_active_rooms gauge\n"+
			"roomly_media_node_active_rooms{node_id=%q} %d\n"+
			"# HELP roomly_media_node_active_participants Active participants on node\n"+
			"# TYPE roomly_media_node_active_participants gauge\n"+
			"roomly_media_node_active_participants{node_id=%q} %d\n"+
			"# HELP roomly_media_node_packet_loss_pct Aggregated packet loss percentage\n"+
			"# TYPE roomly_media_node_packet_loss_pct gauge\n"+
			"roomly_media_node_packet_loss_pct{node_id=%q} %.3f\n",
		s.NodeID, s.Region, healthyVal,
		s.NodeID, s.CPUUtilizationPct,
		s.NodeID, s.NetworkEgressBps,
		s.NodeID, s.NICCapacityBps,
		s.NodeID, s.ActiveRooms,
		s.NodeID, s.ActiveParticipants,
		s.NodeID, s.PacketLossPct,
	)
}

func (c *Collector) sampleNICRates() (int64, int64) {
	rx, tx, ok := readProcNetDev(c.iface)
	if !ok {
		return 0, 0
	}
	now := time.Now()
	if c.lastNetSampleAt.IsZero() {
		c.lastNetSampleAt = now
		c.lastRxBytes = rx
		c.lastTxBytes = tx
		return 0, 0
	}
	elapsed := now.Sub(c.lastNetSampleAt).Seconds()
	if elapsed <= 0 {
		return 0, 0
	}
	var rxBps, txBps int64
	if rx >= c.lastRxBytes {
		rxBps = int64(float64(rx-c.lastRxBytes) * 8.0 / elapsed)
	}
	if tx >= c.lastTxBytes {
		txBps = int64(float64(tx-c.lastTxBytes) * 8.0 / elapsed)
	}
	c.lastNetSampleAt = now
	c.lastRxBytes = rx
	c.lastTxBytes = tx
	return rxBps, txBps
}

func readProcNetDev(iface string) (uint64, uint64, bool) {
	f, err := os.Open("/proc/net/dev")
	if err != nil {
		return 0, 0, false
	}
	defer f.Close()

	scanner := bufio.NewScanner(f)
	for scanner.Scan() {
		line := strings.TrimSpace(scanner.Text())
		if !strings.HasPrefix(line, iface+":") {
			continue
		}
		parts := strings.SplitN(line, ":", 2)
		if len(parts) != 2 {
			return 0, 0, false
		}
		fields := strings.Fields(parts[1])
		if len(fields) < 9 {
			return 0, 0, false
		}
		rx, err1 := strconv.ParseUint(fields[0], 10, 64)
		tx, err2 := strconv.ParseUint(fields[8], 10, 64)
		if err1 != nil || err2 != nil {
			return 0, 0, false
		}
		return rx, tx, true
	}
	return 0, 0, false
}

func readMemoryBytes() (int64, int64) {
	f, err := os.Open("/proc/meminfo")
	if err != nil {
		var m runtime.MemStats
		runtime.ReadMemStats(&m)
		return 8 * 1024 * 1024 * 1024, int64(m.Sys)
	}
	defer f.Close()

	var totalKB, availKB int64
	scanner := bufio.NewScanner(f)
	for scanner.Scan() {
		fields := strings.Fields(scanner.Text())
		if len(fields) < 2 {
			continue
		}
		val, _ := strconv.ParseInt(fields[1], 10, 64)
		switch fields[0] {
		case "MemTotal:":
			totalKB = val
		case "MemAvailable:":
			availKB = val
		}
	}
	if totalKB <= 0 {
		return 8 * 1024 * 1024 * 1024, 0
	}
	return totalKB * 1024, (totalKB - availKB) * 1024
}

func readCPUUsageEstimate() float64 {
	data, err := os.ReadFile("/proc/loadavg")
	if err != nil {
		return 5.0
	}
	fields := strings.Fields(string(data))
	if len(fields) == 0 {
		return 5.0
	}
	load1, err := strconv.ParseFloat(fields[0], 64)
	if err != nil {
		return 5.0
	}
	pct := (load1 / float64(runtime.NumCPU())) * 100.0
	if pct > 100.0 {
		return 100.0
	}
	if pct < 0.0 {
		return 0.0
	}
	return pct
}
