package telemetry

import (
	"strings"
	"testing"
)

type fakeMediaStats struct {
	rooms        int
	participants int
	published    int
	subscribed   int
	lossPct      float64
	jitterMs     float64
	latencyMs    float64
}

func (f fakeMediaStats) FetchMediaStats() (int, int, int, int, float64, float64, float64) {
	return f.rooms, f.participants, f.published, f.subscribed, f.lossPct, f.jitterMs, f.latencyMs
}

func TestCollectorDrainingAndDegradedStates(t *testing.T) {
	c := NewCollector(
		"media-node-1",
		"eu-central",
		"ws://media-node-1:7880",
		"http://media-node-1:7880",
		"eth0",
		10_000_000_000,
		fakeMediaStats{
			rooms:        4,
			participants: 120,
			published:    10,
			subscribed:   240,
			lossPct:      0.4,
			jitterMs:     5.2,
			latencyMs:    18.0,
		},
	)

	snap := c.Sample()
	if snap.HealthStatus != "healthy" {
		t.Fatalf("expected healthy, got %s", snap.HealthStatus)
	}
	if snap.ActiveParticipants != 120 {
		t.Fatalf("expected 120 participants, got %d", snap.ActiveParticipants)
	}

	c.SetDraining(true)
	drainingSnap := c.Sample()
	if drainingSnap.HealthStatus != "draining" {
		t.Fatalf("expected draining, got %s", drainingSnap.HealthStatus)
	}

	prom := c.FormatPrometheus(drainingSnap)
	if !strings.Contains(prom, "roomly_media_node_healthy{node_id=\"media-node-1\",region=\"eu-central\"} 0") {
		t.Fatalf("unexpected prometheus output: %s", prom)
	}
}
