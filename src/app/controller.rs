use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::signal;
use crate::config::Config;
use crate::ui::Dashboard;

pub struct AppController {
    dashboard: Dashboard,
    shutdown: Arc<AtomicBool>,
}

impl AppController {
    pub fn new(config: Config) -> Self {
        if config.should_show_version() {
            println!("pg_activity (Rust version) v{}", env!("CARGO_PKG_VERSION"));
            std::process::exit(0);
        }

        let dashboard = Dashboard::new(config);

        Self {
            dashboard,
            shutdown: Arc::new(AtomicBool::new(false)),
        }
    }

    pub async fn run(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        // Устанавливаем обработчики сигналов
        self.setup_signal_handlers();

        log::info!("Starting pg_activity v{}", env!("CARGO_PKG_VERSION"));

        // Запускаем dashboard
        if let Err(e) = self.dashboard.run().await {
            if !self.should_shutdown() {
                return Err(e);
            }
        }

        log::info!("Shutting down...");
        Ok(())
    }

    fn setup_signal_handlers(&self) {
        let shutdown = self.shutdown.clone();

        tokio::spawn(async move {
            match signal::ctrl_c().await {
                Ok(()) => {
                    log::info!("Received SIGINT, shutting down...");
                    shutdown.store(true, Ordering::Relaxed);
                }
                Err(err) => {
                    log::error!("Unable to listen for shutdown signal: {}", err);
                }
            }
        });
    }

    fn should_shutdown(&self) -> bool {
        self.shutdown.load(Ordering::Relaxed)
    }
}
