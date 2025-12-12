use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc, TimeZone};
use std::time::{Duration, SystemTime};
use std::cmp::Ordering;

// Вспомогательная функция для конвертации SystemTime -> DateTime<Utc>
pub fn system_time_to_datetime(system_time: SystemTime) -> DateTime<Utc> {
    let duration = system_time.duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default();
    Utc.timestamp_opt(duration.as_secs() as i64, duration.subsec_nanos())
        .single()
        .unwrap_or_else(|| Utc.timestamp_opt(0, 0).unwrap())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WaitEventType {
    Lock,
    LwLock,
    BufferPin,
    Activity,
    Extension,
    Client,
    IPC,
    Timeout,
    IO,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaitEvent {
    pub event_type: WaitEventType,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BackendState {
    Active,
    Idle,
    IdleInTransaction,
    IdleInTransactionAborted,
    FastpathFunctionCall,
    Disabled,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Backend {
    pub pid: i32,
    pub database: String,
    pub username: String,
    pub client_addr: Option<String>,
    pub client_hostname: Option<String>,
    pub client_port: Option<i32>,
    pub backend_start: DateTime<Utc>,
    pub state: BackendState,
    pub state_change: DateTime<Utc>,
    pub wait_event_type: Option<WaitEventType>,
    pub wait_event: Option<String>,
    pub query: String,
    pub query_start: Option<DateTime<Utc>>,
    pub xact_start: Option<DateTime<Utc>>,
    pub backend_type: String,
    pub blocking_pids: Vec<i32>,
    pub query_duration: Duration,
    pub xact_duration: Option<Duration>,
}

impl Backend {
    pub fn compare(&self, other: &Self, field: &SortField, order: &SortOrder) -> Ordering {
        let cmp = match field {
            SortField::Pid => self.pid.cmp(&other.pid),
            SortField::Database => self.database.cmp(&other.database),
            SortField::Username => self.username.cmp(&other.username),
            SortField::ClientAddr => {
                let self_addr = self.client_addr.as_deref().unwrap_or("");
                let other_addr = other.client_addr.as_deref().unwrap_or("");
                self_addr.cmp(other_addr)
            }
            SortField::State => format!("{:?}", self.state).cmp(&format!("{:?}", other.state)),
            SortField::Duration => self.query_duration.cmp(&other.query_duration),
            SortField::Query => self.query.cmp(&other.query),
            SortField::Cpu => {
                // TODO: Добавить CPU usage
                Ordering::Equal
            }
            SortField::Memory => {
                // TODO: Добавить memory usage
                Ordering::Equal
            }
        };

        match order {
            SortOrder::Ascending => cmp,
            SortOrder::Descending => cmp.reverse(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseStats {
    pub name: String,
    pub connections: u32,
    pub active_connections: u32,
    pub idle_connections: u32,
    pub idle_in_transaction_connections: u32,
    pub tuples_returned: u64,
    pub tuples_fetched: u64,
    pub tuples_inserted: u64,
    pub tuples_updated: u64,
    pub tuples_deleted: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    pub timestamp: DateTime<Utc>,
    pub hostname: String,
    pub postgres_version: String,
    pub total_connections: u32,
    pub max_connections: u32,
    pub memory_used: u64,
    pub memory_total: u64,
    pub cpu_usage: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SortField {
    Pid,
    Database,
    Username,
    ClientAddr,
    State,
    Duration,
    Query,
    Cpu,
    Memory,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum SortOrder {
    Ascending,
    Descending,
}
