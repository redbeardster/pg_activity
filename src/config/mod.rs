use clap::{Parser, ValueEnum};
use std::path::PathBuf;
use std::time::Duration;

#[derive(Debug, Clone, ValueEnum)]
pub enum OutputFormat {
    Text,
    Json,
}

#[derive(Debug, Clone, ValueEnum)]
pub enum RefreshMode {
    Auto,
    Manual,
}

#[derive(Parser, Debug, Clone)]
#[command(author, version, about = "A top-like application for PostgreSQL server activity monitoring", long_about = None, disable_version_flag = true)]
pub struct Config {
    /// PostgreSQL connection string
    #[arg(long, env = "PGACTIVITY_CONNECTION_STRING", default_value = "")]
    pub connection_string: String,

    /// Database name
    #[arg(short = 'd', long)]
    pub dbname: Option<String>,

    /// Database host
    #[arg(short = 'H', long)]
    pub host: Option<String>,

    /// Database port
    #[arg(short = 'p', long)]
    pub port: Option<u16>,

    /// Database username
    #[arg(short = 'U', long)]
    pub username: Option<String>,

    /// Database password
    #[arg(short = 'W', long, env = "PGPASSWORD")]
    pub password: Option<String>,

    /// Refresh interval in seconds
    #[arg(short = 'r', long, default_value = "2")]
    pub refresh: u64,

    /// Don't query system information
    #[arg(long)]
    pub no_sysinfo: bool,

    /// Show idle processes
    #[arg(short = 'i', long)]
    pub show_idle: bool,

    /// Show blocked processes
    #[arg(short = 'b', long)]
    pub show_blocked: bool,

    /// Show waiting processes
    #[arg(short = 'w', long)]
    pub show_waiting: bool,

    /// Filter by database name
    #[arg(short = 'D', long)]
    pub filter_database: Option<String>,

    /// Filter by username
    #[arg(short = 'u', long)]
    pub filter_user: Option<String>,

    /// Filter by client address
    #[arg(long)]
    pub filter_addr: Option<String>,

    /// Output format
    #[arg(short = 'o', long, value_enum, default_value = "text")]
    pub output: OutputFormat,

    /// Refresh mode
    #[arg(long, value_enum, default_value = "auto")]
    pub mode: RefreshMode,

    /// Wrap queries in output
    #[arg(short = 'W', long)]
    pub wrap_query: bool,

    /// Query wrap width
    #[arg(long, default_value = "40")]
    pub wrap_width: u16,

    /// Sort field
    #[arg(short = 's', long)]
    pub sort: Option<String>,

    /// Reverse sort order
    #[arg(long)]
    pub reverse: bool,

    /// Don't show column headers
    #[arg(long)]
    pub no_headers: bool,

    /// Run in quiet mode
    #[arg(short = 'q', long)]
    pub quiet: bool,

    /// Verbose output
    #[arg(short = 'v', long, action = clap::ArgAction::Count)]
    pub verbose: u8,

    /// Config file path
    #[arg(short = 'c', long)]
    pub config: Option<PathBuf>,

    /// Show version information
    #[arg(long = "version")]
    pub version: bool,
}

impl Config {
    pub fn refresh_interval(&self) -> Duration {
        Duration::from_secs(self.refresh)
    }

    pub fn is_auto_refresh(&self) -> bool {
        matches!(self.mode, RefreshMode::Auto)
    }

    pub fn should_show_version(&self) -> bool {
        self.version
    }
}
