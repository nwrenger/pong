use clap::Parser;
use std::path::PathBuf;
use tracing::error;

pub mod hardware;
pub mod ping;
pub mod server;
pub mod util;

/// Command-line arguments structure using Clap
#[derive(Parser)]
#[command(name = util::PKG_NAME)]
pub struct Args {
    /// Host in the format ip:port
    host: String,

    /// Path to the view folder
    #[arg(short, default_value = "view")]
    view: PathBuf,

    /// Path to the logs folder
    #[arg(short, default_value = "logs")]
    logs: PathBuf,

    /// Time between ping requests
    #[arg(short, long, default_value_t = 60)]
    interval: u64,

    /// Address or url of the ping target server
    #[arg(short, long, default_value = "1.1.1.1")]
    target_server: String,
}

#[tokio::main]
async fn main() {
    util::logging();

    let args = Args::parse();

    // Sanity checks for command-line arguments
    if args.host.is_empty() {
        error!("The host {} is invalid!", args.host);
        std::process::exit(1);
    }
    if !PathBuf::from(&args.view).exists() {
        error!("The path for view content {:?} is invalid!", args.view);
        std::process::exit(1);
    }
    if args.interval == 0 {
        error!("The interval {} is invalid!", args.interval);
        std::process::exit(1);
    }
    if args.target_server.is_empty() {
        error!("The ping target server {} is invalid!", args.target_server);
        std::process::exit(1);
    }

    // Setup monitor task
    ping::monitor_task(&args).await;

    // Start server
    server::start(args).await;
}
