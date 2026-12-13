use std::sync::atomic::{AtomicU64, Ordering};

/// Lightweight thread-safe Prometheus metric registry for control-plane telemetry.
#[derive(Debug, Default)]
pub struct MetricsRegistry {
    pub http_requests_total: AtomicU64,
    pub http_5xx_total: AtomicU64,
    pub auth_failures_total: AtomicU64,
    pub chat_messages_persisted_total: AtomicU64,
    pub scheduler_allocations_total: AtomicU64,
    pub scheduler_rejections_total: AtomicU64,
}

impl MetricsRegistry {
    pub fn render_prometheus(&self) -> String {
        format!(
            concat!(
                "# HELP roomly_http_requests_total Total HTTP requests handled\n",
                "# TYPE roomly_http_requests_total counter\n",
                "roomly_http_requests_total {}\n",
                "# HELP roomly_http_5xx_total Total HTTP 5xx responses\n",
                "# TYPE roomly_http_5xx_total counter\n",
                "roomly_http_5xx_total {}\n",
                "# HELP roomly_auth_failures_total Total authentication failures\n",
                "# TYPE roomly_auth_failures_total counter\n",
                "roomly_auth_failures_total {}\n",
                "# HELP roomly_chat_messages_persisted_total Total chat messages persisted\n",
                "# TYPE roomly_chat_messages_persisted_total counter\n",
                "roomly_chat_messages_persisted_total {}\n",
                "# HELP roomly_scheduler_allocations_total Total successful room placements\n",
                "# TYPE roomly_scheduler_allocations_total counter\n",
                "roomly_scheduler_allocations_total {}\n",
                "# HELP roomly_scheduler_rejections_total Total rejected room placements\n",
                "# TYPE roomly_scheduler_rejections_total counter\n",
                "roomly_scheduler_rejections_total {}\n",
            ),
            self.http_requests_total.load(Ordering::Relaxed),
            self.http_5xx_total.load(Ordering::Relaxed),
            self.auth_failures_total.load(Ordering::Relaxed),
            self.chat_messages_persisted_total.load(Ordering::Relaxed),
            self.scheduler_allocations_total.load(Ordering::Relaxed),
            self.scheduler_rejections_total.load(Ordering::Relaxed),
        )
    }
}
