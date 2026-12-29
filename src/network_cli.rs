use crate::network::{self, Login};
use anyhow::Result;
use serde_json::Value;

use anyhow::{anyhow, ensure};
use serde_json::json;
use std::{io::Read, path::PathBuf, time::Duration};

#[derive(clap::Args)]
pub struct Network {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(clap::Subcommand)]
pub enum Command {
    /// Authorize this CLI in your browser. The code expires in 15 minutes.
    Login,
    /// Revoke this CLI's session and clear its stored credential.
    Logout,
    /// Show the active supplier membership and supported vocabulary.
    Me,
    Profile,
    Listings,
    /// Preview a metadata JSON file locally. Add --confirm to save a private draft.
    Draft {
        file: PathBuf,
        #[arg(long)]
        confirm: bool,
    },
    /// Submit a reviewed draft using the updated_at returned by listings.
    Submit {
        id: String,
        #[arg(long)]
        updated_at: String,
        #[arg(long)]
        confirm: bool,
    },
    #[command(alias = "matches")]
    Requests,
    Request {
        id: String,
    },
    /// Preview a response JSON file locally. Add --confirm to send it to IPTO.
    Respond {
        id: String,
        file: PathBuf,
        #[arg(long)]
        confirm: bool,
    },
    Responses,
    Drives,
    Offers,
    Orders,
}

fn document(file: &PathBuf) -> Result<Value> {
    let mut bytes = Vec::new();
    let f = std::fs::File::open(file)?;
    ensure!(f.metadata()?.is_file(), "Expected a regular JSON file");
    f.take(16385).read_to_end(&mut bytes)?;
    ensure!(bytes.len() <= 16384, "Metadata limit is 16 KiB");
    Ok(serde_json::from_slice(&bytes)?)
}

fn failure(message: &'static str) -> anyhow::Error {
    anyhow!(match message {
        "sign_in" => "Sign in with network login.",
        "keyring" => "Unlock the OS credential store and retry. No plaintext fallback is used.",
        "terms" => "An authorized signer must accept the current terms in the supplier workspace.",
        "review_on_web" => "Review this listing and its additional fields on the supplier website.",
        "revoke_in_account" => "Local credential removed. Revoke this device in Network → Account.",
        "invalid_input" => "Check the ID and JSON fields. Only supplier metadata is allowed.",
        "unavailable" =>
            "IPTO Network is unavailable. Check current status before retrying a write.",
        other => other,
    })
}

impl Network {
    pub async fn run(&self) -> Result<Value> {
        let app = match env!("CARGO_PKG_NAME") {
            "dmt-cli" => "dmt-cli",
            "ipto-cli" => "ipto-cli",
            "rl-studio" => "rl-studio-cli",
            "ipto-network" => "ipto-network",
            _ => anyhow::bail!("Unknown network client"),
        };
        let mut id = "";
        let mut data = Value::Null;
        let mut preview = false;
        let action = match &self.command {
            Command::Login => {
                let auth = Login::start(app).await.map_err(failure)?;
                eprintln!(
                    "Visit {} and enter {} on your own device. Check the account before approving.",
                    auth.display["verification_uri"].as_str().unwrap(),
                    auth.display["user_code"].as_str().unwrap()
                );
                for _ in 0..180 {
                    tokio::time::sleep(Duration::from_secs(5)).await;
                    let result = auth.poll(app).await.map_err(failure)?;
                    if result["connected"] == true {
                        return Ok(result);
                    }
                }
                anyhow::bail!("Code expired. Start network login again.")
            }
            Command::Logout => "logout",
            Command::Me => "me",
            Command::Profile => "profile",
            Command::Listings => "listings",
            Command::Requests => "requests",
            Command::Drives => "drives",
            Command::Responses => "responses",
            Command::Offers => "offers",
            Command::Orders => "orders",
            Command::Request { id: key } => {
                id = key;
                "request"
            }
            Command::Draft { file, confirm } => {
                data = document(file)?;
                preview = !confirm;
                "draft"
            }
            Command::Submit {
                id: key,
                updated_at,
                confirm,
            } => {
                id = key;
                data = json!({"updated_at":updated_at});
                preview = !confirm;
                "submit"
            }
            Command::Respond {
                id: key,
                file,
                confirm,
            } => {
                id = key;
                data = document(file)?;
                preview = !confirm;
                "respond"
            }
        };
        if preview {
            let (path, _) = network::endpoint(action, id, &data).map_err(failure)?;
            return Ok(json!({"sent":false, "path":path, "preview":data}));
        }
        network::call(app, action, id, data).await.map_err(failure)
    }
}
