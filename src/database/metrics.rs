use crate::types::{Backend, DatabaseStats, SystemInfo};
use std::time::Duration;
use sysinfo::{System, SystemExt, CpuExt};

pub struct MetricsCollector {
    pub system: System,
}

impl MetricsCollector {
    pub fn new() -> Self {
        let mut system = System::new_all();
        system.refresh_all();
        Self { system }
    }

    pub fn refresh(&mut self) {
        self.system.refresh_all();
    }

    pub fn collect_system_info(&mut self, postgres_version: &str, total_connections: u32, max_connections: u32) -> SystemInfo {
        self.refresh();

        SystemInfo {
            timestamp: chrono::Utc::now(),
            hostname: self.system.host_name().unwrap_or_else(|| "unknown".to_string()),
            postgres_version: postgres_version.to_string(),
            total_connections,
            max_connections,
            memory_used: self.system.used_memory(),
            memory_total: self.system.total_memory(),
            cpu_usage: self.system.global_cpu_info().cpu_usage(),
        }
    }

    pub fn calculate_query_stats(backends: &[Backend]) -> (Duration, usize, usize, usize) {
        let mut total_duration = Duration::ZERO;
        let mut active_count = 0;
        let mut idle_count = 0;
        let mut blocked_count = 0;

        for backend in backends {
            total_duration += backend.query_duration;

            match backend.state {
                crate::types::BackendState::Active => active_count += 1,
                crate::types::BackendState::Idle => idle_count += 1,
                _ => {}
            }

            if !backend.blocking_pids.is_empty() {
                blocked_count += 1;
            }
        }

        (total_duration, active_count, idle_count, blocked_count)
    }

    pub fn calculate_database_totals(db_stats: &[DatabaseStats]) -> (u32, u64, u64, u64, u64, u64) {
        let mut total_connections = 0;
        let mut total_returned = 0;
        let mut total_fetched = 0;
        let mut total_inserted = 0;
        let mut total_updated = 0;
        let mut total_deleted = 0;

        for stats in db_stats {
            total_connections += stats.connections;
            total_returned += stats.tuples_returned;
            total_fetched += stats.tuples_fetched;
            total_inserted += stats.tuples_inserted;
            total_updated += stats.tuples_updated;
            total_deleted += stats.tuples_deleted;
        }

        (total_connections, total_returned, total_fetched, total_inserted, total_updated, total_deleted)
    }
}
