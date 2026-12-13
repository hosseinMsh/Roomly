package main

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"io"
	"log/slog"
	"net/http"
	"os"
	"os/signal"
	"strconv"
	"strings"
	"syscall"
	"time"

	"github.com/roomly/media-agent/internal/telemetry"
)

func envOr(key, fallback string) string {
	if v := strings.TrimSpace(os.Getenv(key)); v != "" {
		return v
	}
	return fallback
}

func main() {
	logger := slog.New(slog.NewJSONHandler(os.Stdout, nil))

	nodeID := envOr("MEDIA_NODE_ID", "media-local-1")
	region := envOr("MEDIA_NODE_REGION", "local")
	wsURL := envOr("LIVEKIT_PUBLIC_WS_URL", "ws://localhost:7880")
	apiURL := envOr("LIVEKIT_API_URL", "http://localhost:7880")
	iface := envOr("MEDIA_NIC_IFACE", "eth0")
	schedulerURL := strings.TrimRight(envOr("SCHEDULER_HTTP_URL", "http://localhost:8080"), "/")
	listenAddr := envOr("AGENT_LISTEN_ADDR", ":9100")

	nicCap, err := strconv.ParseInt(envOr("MEDIA_NIC_CAPACITY_BPS", "1000000000"), 10, 64)
	if err != nil || nicCap <= 0 {
		nicCap = 1_000_000_000
	}

	collector := telemetry.NewCollector(nodeID, region, wsURL, apiURL, iface, nicCap, nil)
	httpClient := &http.Client{Timeout: 5 * time.Second}

	mux := http.NewServeMux()
	mux.HandleFunc("/healthz", func(w http.ResponseWriter, _ *http.Request) {
		w.WriteHeader(http.StatusOK)
		_, _ = w.Write([]byte("ok\n"))
	})
	mux.HandleFunc("/metrics", func(w http.ResponseWriter, _ *http.Request) {
		snap := collector.Sample()
		w.Header().Set("Content-Type", "text/plain; version=0.0.4")
		_, _ = w.Write([]byte(collector.FormatPrometheus(snap)))
	})
	mux.HandleFunc("/drain", func(w http.ResponseWriter, r *http.Request) {
		if r.Method != http.MethodPost {
			w.WriteHeader(http.StatusMethodNotAllowed)
			return
		}
		collector.SetDraining(true)
		w.Header().Set("Content-Type", "application/json")
		_ = json.NewEncoder(w).Encode(map[string]any{"node_id": nodeID, "draining": true})
	})

	srv := &http.Server{
		Addr:              listenAddr,
		Handler:           mux,
		ReadHeaderTimeout: 5 * time.Second,
	}

	ctx, stop := signal.NotifyContext(context.Background(), syscall.SIGINT, syscall.SIGTERM)
	defer stop()

	go func() {
		logger.Info("starting roomly-media-agent", "node_id", nodeID, "addr", listenAddr)
		if err := srv.ListenAndServe(); err != nil && !errors.Is(err, http.ErrServerClosed) {
			logger.Error("agent HTTP server failed", "error", err)
		}
	}()

	registerNode(ctx, httpClient, schedulerURL, collector.Sample(), logger)

	ticker := time.NewTicker(5 * time.Second)
	defer ticker.Stop()

	for {
		select {
		case <-ctx.Done():
			logger.Info("shutting down roomly-media-agent")
			shutdownCtx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
			_ = srv.Shutdown(shutdownCtx)
			cancel()
			return
		case <-ticker.C:
			sendHeartbeat(ctx, httpClient, schedulerURL, collector.Sample(), logger)
		}
	}
}

func registerNode(ctx context.Context, client *http.Client, baseURL string, snap telemetry.NodeSnapshot, logger *slog.Logger) {
	payload, _ := json.Marshal(map[string]any{
		"node_id":            snap.NodeID,
		"region":             snap.Region,
		"ws_url":             snap.WSURL,
		"api_url":            snap.APIURL,
		"nic_capacity_bps":   snap.NICCapacityBps,
		"memory_total_bytes": snap.MemoryTotalBytes,
		"cpu_cores":          snap.CPUCores,
	})
	req, err := http.NewRequestWithContext(ctx, http.MethodPost, baseURL+"/api/v1/internal/scheduler/nodes/register", bytes.NewReader(payload))
	if err != nil {
		return
	}
	req.Header.Set("Content-Type", "application/json")
	resp, err := client.Do(req)
	if err != nil {
		logger.Warn("scheduler registration failed; will retry via heartbeat", "error", err)
		return
	}
	_, _ = io.Copy(io.Discard, resp.Body)
	_ = resp.Body.Close()
}

func sendHeartbeat(ctx context.Context, client *http.Client, baseURL string, snap telemetry.NodeSnapshot, logger *slog.Logger) {
	payload, _ := json.Marshal(snap)
	url := baseURL + "/api/v1/internal/scheduler/nodes/" + snap.NodeID + "/heartbeat"
	req, err := http.NewRequestWithContext(ctx, http.MethodPost, url, bytes.NewReader(payload))
	if err != nil {
		return
	}
	req.Header.Set("Content-Type", "application/json")
	resp, err := client.Do(req)
	if err != nil {
		logger.Warn("scheduler heartbeat failed", "error", err)
		return
	}
	_, _ = io.Copy(io.Discard, resp.Body)
	_ = resp.Body.Close()
}
