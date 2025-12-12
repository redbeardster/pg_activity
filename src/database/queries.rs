use tokio_postgres::Client;
use chrono::{Utc, TimeZone};
use std::time::{Duration, SystemTime};
use crate::types::*;

pub struct Queries;

impl Queries {
    pub async fn get_backends(client: &Client) -> Result<Vec<Backend>, tokio_postgres::Error> {
        let query = r#"
            SELECT
                pid,
                COALESCE(datname::text, '') as database,
                COALESCE(usename::text, '') as username,
                client_addr::text,
                client_hostname,
                client_port,
                backend_start,
                state,
                state_change,
                wait_event_type,
                wait_event,
                COALESCE(query, '') as query,
                query_start,
                xact_start,
                COALESCE(backend_type, '') as backend_type,
                (
                    SELECT array_agg(blocking_pid)
                    FROM pg_blocking_pids(sa.pid) AS blocking_pid
                ) as blocking_pids
            FROM pg_stat_activity sa
            WHERE pid <> pg_backend_pid()
            AND state IS NOT NULL
            ORDER BY pid
        "#;

        let rows = client.query(query, &[]).await?;

        let now = SystemTime::now();
        let mut backends = Vec::with_capacity(rows.len());

        for row in rows {
            let pid: i32 = row.get(0);
            let database: String = row.get(1);
            let username: String = row.get(2);
            let client_addr: Option<String> = row.get(3);
            let client_hostname: Option<String> = row.get(4);
            let client_port: Option<i32> = row.get(5);

            // Используем Option для временных меток
            let backend_start: Option<SystemTime> = row.get(6);
            let backend_start = backend_start.map(system_time_to_datetime)
                .unwrap_or_else(|| Utc.timestamp_opt(0, 0).unwrap());

            let state_str: Option<String> = row.get(7);
            let state = match state_str.as_deref() {
                Some("active") => BackendState::Active,
                Some("idle") => BackendState::Idle,
                Some("idle in transaction") => BackendState::IdleInTransaction,
                Some("idle in transaction (aborted)") => BackendState::IdleInTransactionAborted,
                Some("fastpath function call") => BackendState::FastpathFunctionCall,
                Some("disabled") => BackendState::Disabled,
                _ => BackendState::Unknown,
            };

            let state_change: Option<SystemTime> = row.get(8);
            let state_change = state_change.map(system_time_to_datetime)
                .unwrap_or_else(|| Utc.timestamp_opt(0, 0).unwrap());

            let wait_event_type: Option<String> = row.get(9);
            let wait_event: Option<String> = row.get(10);
            let query_text: String = row.get(11);

            let query_start: Option<SystemTime> = row.get(12);
            let query_start = query_start.map(system_time_to_datetime);

            let xact_start: Option<SystemTime> = row.get(13);
            let xact_start = xact_start.map(system_time_to_datetime);

            let backend_type: String = row.get(14);
            let blocking_pids: Option<Vec<i32>> = row.get(15);

            // Вычисляем длительность запроса
            let query_duration = if let Some(qs) = query_start {
                let qs_system: SystemTime = qs.into();
                now.duration_since(qs_system)
                    .unwrap_or(Duration::ZERO)
            } else {
                Duration::ZERO
            };

            // Вычисляем длительность транзакции
            let xact_duration = xact_start.map(|xs| {
                let xs_system: SystemTime = xs.into();
                now.duration_since(xs_system)
                    .unwrap_or(Duration::ZERO)
            });

            // Преобразуем тип события ожидания
            let wait_event_type_enum = wait_event_type.map(|wet| {
                match wet.as_str() {
                    "Lock" => WaitEventType::Lock,
                    "LWLock" => WaitEventType::LwLock,
                    "BufferPin" => WaitEventType::BufferPin,
                    "Activity" => WaitEventType::Activity,
                    "Extension" => WaitEventType::Extension,
                    "Client" => WaitEventType::Client,
                    "IPC" => WaitEventType::IPC,
                    "Timeout" => WaitEventType::Timeout,
                    "IO" => WaitEventType::IO,
                    _ => WaitEventType::Other,
                }
            });

            backends.push(Backend {
                pid,
                database,
                username,
                client_addr,
                client_hostname,
                client_port,
                backend_start,
                state,
                state_change,
                wait_event_type: wait_event_type_enum,
                wait_event,
                query: query_text,
                query_start,
                xact_start,
                backend_type,
                blocking_pids: blocking_pids.unwrap_or_default(),
                query_duration,
                xact_duration,
            });
        }

        Ok(backends)
    }

    pub async fn get_database_stats(client: &Client) -> Result<Vec<DatabaseStats>, tokio_postgres::Error> {
        let query = r#"
            SELECT
                d.datname as name,
                COALESCE(count(s.*), 0)::integer as connections,
                COALESCE(count(s.*) FILTER (WHERE s.state = 'active'), 0)::integer as active_connections,
                COALESCE(count(s.*) FILTER (WHERE s.state = 'idle'), 0)::integer as idle_connections,
                COALESCE(count(s.*) FILTER (WHERE s.state = 'idle in transaction'), 0)::integer as idle_in_transaction_connections,
                COALESCE(d.tup_returned, 0)::bigint as tuples_returned,
                COALESCE(d.tup_fetched, 0)::bigint as tuples_fetched,
                COALESCE(d.tup_inserted, 0)::bigint as tuples_inserted,
                COALESCE(d.tup_updated, 0)::bigint as tuples_updated,
                COALESCE(d.tup_deleted, 0)::bigint as tuples_deleted
            FROM pg_stat_database d
            LEFT JOIN pg_stat_activity s ON d.datname = s.datname
            WHERE d.datname IS NOT NULL
            GROUP BY d.datname, d.tup_returned, d.tup_fetched, d.tup_inserted, d.tup_updated, d.tup_deleted
            ORDER BY d.datname
        "#;

        let rows = client.query(query, &[]).await?;
        let mut stats = Vec::with_capacity(rows.len());

        for row in rows {
            stats.push(DatabaseStats {
                name: row.get(0),
                connections: row.get(1),
                active_connections: row.get(2),
                idle_connections: row.get(3),
                idle_in_transaction_connections: row.get(4),
                tuples_returned: row.get::<_, i64>(5) as u64,
                tuples_fetched: row.get::<_, i64>(6) as u64,
                tuples_inserted: row.get::<_, i64>(7) as u64,
                tuples_updated: row.get::<_, i64>(8) as u64,
                tuples_deleted: row.get::<_, i64>(9) as u64,
            });
        }

        Ok(stats)
    }

    pub async fn get_current_database(client: &Client) -> Result<String, tokio_postgres::Error> {
        let row = client.query_one("SELECT current_database()", &[]).await?;
        Ok(row.get(0))
    }

    pub async fn terminate_backend(client: &Client, pid: i32) -> Result<bool, tokio_postgres::Error> {
        let query = format!("SELECT pg_terminate_backend({})", pid);
        let row = client.query_one(&query, &[]).await?;
        Ok(row.get(0))
    }

    pub async fn cancel_backend(client: &Client, pid: i32) -> Result<bool, tokio_postgres::Error> {
        let query = format!("SELECT pg_cancel_backend({})", pid);
        let row = client.query_one(&query, &[]).await?;
        Ok(row.get(0))
    }
}
