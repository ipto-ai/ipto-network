use anyhow::Result;
use clap::{Parser, Subcommand};
use ipto_sdk::network;
use serde_json::json;
mod mcp;
mod network_cli;
mod skills;

#[derive(Parser)]
#[command(version, about = "Connect to the IPTO data marketplace as a supplier")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run the read-only Model Context Protocol server on stdio.
    Mcp,
    /// Print a local MCP configuration without changing settings.
    McpConfig,
    /// List, print or install the bundled agent skills.
    Skills(skills::Skills),
    #[command(flatten)]
    Supplier(network_cli::Command),
}

#[tokio::main]
async fn main() -> Result<()> {
    let output = match Cli::parse().command {
        Command::Mcp => return mcp::serve().await,
        Command::McpConfig => json!({"mcpServers":{"ipto-network":{
            "command":std::env::current_exe()?, "args":["mcp"]
        }}}),
        Command::Skills(s) => return s.run(),
        Command::Supplier(command) => network_cli::Network { command }.run().await?,
    };
    println!("{output}");
    Ok(())
}
