//! `veil-mist`: reports that Mist is a research project without features.

use std::process::ExitCode;

use clap::{Parser, Subcommand};
use serde_json::json;

/// Version of the machine-readable output, defined in the Veil repository
/// (docs/protocols/component-contract.md).
const CONTRACT_VERSION: u32 = 1;

#[derive(Parser)]
#[command(
    name = "veil-mist",
    version,
    about = "Mist, planned traffic analysis resistance for Veil. It does not protect traffic yet."
)]
struct Cli {
    /// Print one JSON object instead of text
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Show the state of Mist
    Status,
    /// Show version information
    Version,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let version = env!("CARGO_PKG_VERSION");
    let (text, data) = match cli.command {
        Command::Status => (
            "Mist is in research. It does not protect traffic.".to_owned(),
            json!({ "version": version, "state": "not-implemented" }),
        ),
        Command::Version => (
            format!("veil-mist {version}"),
            json!({ "version": version, "interface_version": veil_mist::INTERFACE_VERSION }),
        ),
    };
    if cli.json {
        let envelope = json!({
            "contract_version": CONTRACT_VERSION,
            "component": "mist",
            "ok": true,
            "data": data,
        });
        println!("{envelope}");
    } else {
        println!("{text}");
    }
    ExitCode::SUCCESS
}
