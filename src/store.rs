//! Agent state on disk. The private key is written 0600 in a 0700 directory and
//! never sent anywhere.

use std::fs;
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path;

use serde::{Deserialize, Serialize};

const STATE: &str = "state.json";
const KEY: &str = "agent.key";
const CERT: &str = "agent.crt";
const CA: &str = "ca.crt";

#[derive(Debug, Serialize, Deserialize)]
pub struct State {
    pub server: String,
    pub agent_port: u16,
    pub component_id: String,
    pub asset_id: String,
}

impl State {
    pub fn exists(dir: &Path) -> bool {
        dir.join(STATE).exists()
    }

    pub fn load(dir: &Path) -> anyhow::Result<Self> {
        Ok(serde_json::from_slice(&fs::read(dir.join(STATE))?)?)
    }

    pub fn save(
        &self,
        dir: &Path,
        key_pem: &str,
        cert_pem: &str,
        ca_pem: &str,
    ) -> anyhow::Result<()> {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
        private(dir.join(KEY).as_path(), key_pem)?;
        fs::write(dir.join(CERT), cert_pem)?;
        fs::write(dir.join(CA), ca_pem)?;
        // Written last: its presence means enrollment completed.
        fs::write(dir.join(STATE), serde_json::to_vec_pretty(self)?)?;
        Ok(())
    }

    /// (key, cert, ca) PEM bytes.
    pub fn read_material(dir: &Path) -> anyhow::Result<(Vec<u8>, Vec<u8>, Vec<u8>)> {
        Ok((
            fs::read(dir.join(KEY))?,
            fs::read(dir.join(CERT))?,
            fs::read(dir.join(CA))?,
        ))
    }

    /// Atomically swaps key and certificate after a renewal.
    pub fn replace_identity(
        dir: &Path,
        key_pem: &str,
        cert_pem: &str,
        ca_pem: &str,
    ) -> anyhow::Result<()> {
        private(dir.join("agent.key.new").as_path(), key_pem)?;
        fs::write(dir.join("agent.crt.new"), cert_pem)?;
        fs::write(dir.join(CA), ca_pem)?;
        fs::rename(dir.join("agent.key.new"), dir.join(KEY))?;
        fs::rename(dir.join("agent.crt.new"), dir.join(CERT))?;
        Ok(())
    }
}

fn private(path: &Path, content: &str) -> anyhow::Result<()> {
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?;
    f.write_all(content.as_bytes())?;
    Ok(())
}
