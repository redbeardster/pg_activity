use tokio_postgres::{Client, Error, NoTls};
use crate::config::Config;

pub struct DatabaseConnection {
    pub client: Client,
}

impl DatabaseConnection {
    pub async fn connect(config: &Config) -> Result<Self, Error> {
        let connection_string = Self::build_connection_string(config);

        log::debug!("Connecting to: {}", connection_string);

        let (client, connection) = tokio_postgres::connect(&connection_string, NoTls).await?;

        // Spawn connection task
        tokio::spawn(async move {
            if let Err(e) = connection.await {
                log::error!("Connection error: {}", e);
            }
        });

        Ok(Self { client })
    }

    fn build_connection_string(config: &Config) -> String {
        let mut params = Vec::new();

        if let Some(host) = &config.host {
            params.push(format!("host={}", host));
        }

        if let Some(port) = config.port {
            params.push(format!("port={}", port));
        }

        if let Some(dbname) = &config.dbname {
            params.push(format!("dbname={}", dbname));
        }

        if let Some(username) = &config.username {
            params.push(format!("user={}", username));
        }

        if let Some(password) = &config.password {
            params.push(format!("password={}", password));
        }

        // Если указана полная строка подключения, используем её
        if !config.connection_string.is_empty() {
            return config.connection_string.clone();
        }

        if params.is_empty() {
            "host=localhost dbname=postgres user=postgres".to_string()
        } else {
            params.join(" ")
        }
    }

    pub async fn get_postgres_version(&self) -> Result<String, Error> {
        let row = self.client.query_one("SELECT version()", &[]).await?;
        Ok(row.get(0))
    }

    pub async fn get_max_connections(&self) -> Result<i64, Error> {
        let row = self.client.query_one("SHOW max_connections", &[]).await?;
        let max_conn: String = row.get(0);
        Ok(max_conn.parse().unwrap_or(100))
    }

    pub async fn check_connection(&self) -> Result<(), Error> {
        self.client.simple_query("SELECT 1").await?;
        Ok(())
    }
}
