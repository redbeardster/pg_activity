mod config;
mod database;
mod ui;
mod app;
mod types;

use clap::Parser;
use config::Config;
use app::AppController;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Парсим аргументы командной строки
    let config = Config::parse();

    // Настраиваем логирование
    env_logger::Builder::new()
        .filter_level(match config.verbose {
            0 => log::LevelFilter::Warn,
            1 => log::LevelFilter::Info,
            2 => log::LevelFilter::Debug,
            _ => log::LevelFilter::Trace,
        })
        .format_timestamp(None)
        .format_target(false)
        .init();

    // Создаем и запускаем приложение
    let mut app = AppController::new(config);

    if let Err(e) = app.run().await {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }

    Ok(())
}
