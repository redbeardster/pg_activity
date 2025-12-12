# pg_activity (Rust Implementation)

A top-like application for PostgreSQL server activity monitoring, written in Rust. This is a Rust implementation inspired by the original [pg_activity](https://github.com/dalibo/pg_activity) Python project.

## Features

- **Real-time monitoring** of PostgreSQL server activity
- **Interactive TUI** with keyboard navigation
- **Process filtering** by database, user, client address
- **Sorting** by various columns (PID, database, user, state, duration, etc.)
- **Query details** view with full query text
- **System information** display (CPU, memory, connections)
- **Database statistics** overview
- **Configurable refresh intervals**
- **Multiple output formats** (text, JSON)

## Installation

### From Source

```bash
git clone <repository-url>
cd pg_activity
cargo build --release
```

The binary will be available at `target/release/pg_activity`.

## Usage

### Basic Usage

```bash
# Connect to local PostgreSQL with default settings
./pg_activity

# Connect to specific host and database
./pg_activity -H localhost -p 5432 -d mydb -U myuser

# Use connection string
./pg_activity --connection-string "host=localhost port=5432 dbname=mydb user=myuser"
```

### Command Line Options

- `-H, --host <HOST>`: Database host
- `-p, --port <PORT>`: Database port  
- `-d, --dbname <DBNAME>`: Database name
- `-U, --username <USERNAME>`: Database username
- `--connection-string <STRING>`: Full PostgreSQL connection string
- `-r, --refresh <SECONDS>`: Refresh interval (default: 2)
- `-i, --show-idle`: Show idle processes
- `-b, --show-blocked`: Show blocked processes
- `-w, --show-waiting`: Show waiting processes
- `--mode <MODE>`: Refresh mode (auto/manual)
- `-o, --output <FORMAT>`: Output format (text/json)

### Interactive Controls

- **Navigation:**
  - `↑/↓`: Select process
  - `←/→`: Select column
  - `+/-`: Adjust column width
  - `=`: Reset column widths

- **Actions:**
  - `[p]`: Pause/Resume refresh
  - `[r]`: Refresh now
  - `[k]`: Kill selected process
  - `[c]`: Cancel selected query
  - `[Enter]`: Show query details

- **Filtering:**
  - `[i]`: Toggle idle processes
  - `[w]`: Toggle waiting processes  
  - `[b]`: Toggle blocked processes
  - `[f]`: Set filter

- **Display:**
  - `[s]`: Change sort column
  - `[R]`: Reverse sort order
  - `[F1/h/?]`: Show help
  - `[q/ESC]`: Quit

## Configuration

You can set the PostgreSQL connection string using the environment variable:

```bash
export PGACTIVITY_CONNECTION_STRING="host=localhost port=5432 dbname=mydb user=myuser"
./pg_activity
```

## Requirements

- Rust 1.70+ (for building)
- PostgreSQL 9.6+ (for monitoring)
- Terminal with color support

## Dependencies

- **ratatui**: Terminal UI framework
- **tokio**: Async runtime
- **tokio-postgres**: PostgreSQL client
- **crossterm**: Cross-platform terminal manipulation
- **clap**: Command line argument parsing
- **chrono**: Date and time handling
- **sysinfo**: System information

## Development Status

This is a Rust reimplementation of the original pg_activity tool. Current status:

✅ **Completed:**
- Basic TUI interface
- PostgreSQL connection and queries
- Process listing and filtering
- System information display
- Command line interface
- Interactive controls

🚧 **In Progress:**
- Query execution plans
- Advanced filtering options
- Configuration file support
- Additional output formats

## Contributing

Contributions are welcome! Please feel free to submit issues and pull requests.

## License

This project is licensed under the PostgreSQL License, same as the original pg_activity.

## Acknowledgments

This project is inspired by and aims to be compatible with the original [pg_activity](https://github.com/dalibo/pg_activity) by Dalibo.