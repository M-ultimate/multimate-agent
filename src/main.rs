//! multimate-agent: enrolls once, then reports heartbeat, inventory and metrics
//! over mutual TLS. It executes no free-form command; predefined actions
//! arrive in milestone M3.

mod facts;
mod metrics;
mod store;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use anyhow::{bail, Context};
use clap::{Parser, Subcommand};
use multimate_proto::agent::v1::agent_service_client::AgentServiceClient;
use multimate_proto::agent::v1::{HeartbeatRequest, InventoryReport, MetricBatch};
use multimate_proto::enrollment::v1::enrollment_service_client::EnrollmentServiceClient;
use multimate_proto::enrollment::v1::renewal_service_client::RenewalServiceClient;
use multimate_proto::enrollment::v1::{ComponentKind, EnrollRequest, RenewRequest};
use tonic::transport::{Certificate, Channel, ClientTlsConfig, Identity};
use tracing_subscriber::EnvFilter;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const INVENTORY_EVERY: Duration = Duration::from_secs(300);
const METRICS_EVERY: Duration = Duration::from_secs(15);

#[derive(Parser)]
#[command(name = "multimate-agent", version, about = "M-Ultimate agent")]
struct Cli {
    /// Where the key, certificates and state are kept (mode 0700).
    #[arg(
        long,
        env = "MULTIMATE_AGENT_STATE",
        default_value = "/var/lib/multimate-agent"
    )]
    state_dir: PathBuf,
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Enroll this machine with a one-time token.
    Enroll {
        /// Server host name as written in its certificate.
        #[arg(long)]
        server: String,
        #[arg(long, default_value_t = 8444)]
        enroll_port: u16,
        #[arg(long, default_value_t = 8445)]
        agent_port: u16,
        /// One-time token. Prefer the env var to keep it out of `ps`.
        #[arg(long, env = "MULTIMATE_ENROLL_TOKEN", hide_env_values = true)]
        token: String,
        /// CA certificate given with the token.
        #[arg(long)]
        ca_file: PathBuf,
        /// SHA-256 fingerprint given with the token; the CA file must match it.
        #[arg(long)]
        ca_fingerprint: String,
    },
    /// Run the agent loop.
    Run,
    /// Print what the agent would report, without contacting the server.
    Facts,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();
    let cli = Cli::parse();
    match cli.command {
        Cmd::Enroll {
            server,
            enroll_port,
            agent_port,
            token,
            ca_file,
            ca_fingerprint,
        } => {
            enroll(
                &cli.state_dir,
                &server,
                enroll_port,
                agent_port,
                &token,
                &ca_file,
                &ca_fingerprint,
            )
            .await
        }
        Cmd::Run => run(&cli.state_dir).await,
        Cmd::Facts => {
            let f = facts::collect();
            println!("{f:#?}");
            println!("{:#?}", facts::interfaces());
            Ok(())
        }
    }
}

async fn enroll(
    dir: &std::path::Path,
    server: &str,
    enroll_port: u16,
    agent_port: u16,
    token: &str,
    ca_file: &std::path::Path,
    expected_fp: &str,
) -> anyhow::Result<()> {
    if store::State::exists(dir) {
        bail!("already enrolled; remove {} to enroll again", dir.display());
    }
    let ca_pem = std::fs::read_to_string(ca_file)
        .with_context(|| format!("reading {}", ca_file.display()))?;
    let actual = multimate_pki::fingerprint_sha256(&ca_pem)?;
    if !actual.eq_ignore_ascii_case(expected_fp.trim()) {
        bail!("CA fingerprint mismatch: file has {actual}, token says {expected_fp}. Refusing to trust it.");
    }

    let facts = facts::collect();
    let (csr_pem, key_pem) = multimate_pki::generate_csr(&facts.hostname)?;
    let tls = ClientTlsConfig::new()
        .ca_certificate(Certificate::from_pem(&ca_pem))
        .domain_name(server);
    let channel = Channel::from_shared(format!("https://{server}:{enroll_port}"))?
        .tls_config(tls)?
        .connect()
        .await
        .context("connecting to the enrollment endpoint")?;
    let resp = EnrollmentServiceClient::new(channel)
        .enroll(EnrollRequest {
            token: token.to_owned(),
            csr_pem,
            component: ComponentKind::Agent as i32,
            component_version: VERSION.into(),
            facts: Some(facts),
        })
        .await
        .map_err(|s| anyhow::anyhow!("enrollment refused: {}", s.message()))?
        .into_inner();

    store::State {
        server: server.into(),
        agent_port,
        component_id: resp.component_id.clone(),
        asset_id: resp.asset_id.clone(),
    }
    .save(dir, &key_pem, &resp.certificate_pem, &resp.ca_chain_pem)?;
    println!(
        "enrolled as {} (asset {})",
        resp.component_id, resp.asset_id
    );
    Ok(())
}

async fn connect(dir: &std::path::Path, st: &store::State) -> anyhow::Result<Channel> {
    let (key, cert, ca) = store::State::read_material(dir)?;
    let tls = ClientTlsConfig::new()
        .ca_certificate(Certificate::from_pem(ca))
        .identity(Identity::from_pem(cert, key))
        .domain_name(&st.server);
    Ok(
        Channel::from_shared(format!("https://{}:{}", st.server, st.agent_port))?
            .tls_config(tls)?
            .connect_timeout(Duration::from_secs(10))
            .connect()
            .await?,
    )
}

async fn run(dir: &std::path::Path) -> anyhow::Result<()> {
    let st =
        store::State::load(dir).context("not enrolled yet: run `multimate-agent enroll` first")?;
    tracing::info!(component_id = %st.component_id, server = %st.server, "agent starting");
    let started = Instant::now();
    let mut backoff = Duration::from_secs(1);
    loop {
        match session(dir, &st, started).await {
            Ok(()) => return Ok(()),
            Err(e) if e.to_string().contains("MU-ENR-003") => {
                tracing::error!("certificate revoked by the server; stopping");
                bail!("revoked");
            }
            Err(e) => {
                tracing::warn!(error = %e, retry_in = ?backoff, "connection lost");
                tokio::time::sleep(backoff).await;
                backoff = (backoff * 2).min(Duration::from_secs(60));
            }
        }
    }
}

/// One connected session; returns Err when the connection must be rebuilt.
async fn session(dir: &std::path::Path, st: &store::State, started: Instant) -> anyhow::Result<()> {
    let channel = connect(dir, st).await?;
    let mut client = AgentServiceClient::new(channel.clone());
    let mut sampler = metrics::Sampler::new();
    let mut next_inventory = Instant::now();
    let mut next_metrics = Instant::now();
    let mut next_heartbeat = Instant::now();

    loop {
        let now = Instant::now();
        if now >= next_heartbeat {
            let r = client
                .heartbeat(HeartbeatRequest {
                    agent_version: VERSION.into(),
                    sent_at: Some(now_ts()),
                    uptime_seconds: started.elapsed().as_secs(),
                })
                .await
                .map_err(|s| anyhow::anyhow!("{}", s.message()))?
                .into_inner();
            next_heartbeat =
                now + Duration::from_secs(r.next_heartbeat_seconds.clamp(5, 300) as u64);
            if r.renew_certificate {
                renew(dir, channel.clone()).await?;
                return Err(anyhow::anyhow!("certificate renewed; reconnecting"));
            }
        }
        if now >= next_inventory {
            client
                .report_inventory(InventoryReport {
                    facts: Some(facts::collect()),
                    interfaces: facts::interfaces(),
                    services: vec![],
                })
                .await
                .map_err(|s| anyhow::anyhow!("{}", s.message()))?;
            next_inventory = now + INVENTORY_EVERY;
            tracing::debug!("inventory sent");
        }
        if now >= next_metrics {
            let batch = MetricBatch {
                metrics: sampler.sample(),
            };
            if !batch.metrics.is_empty() {
                client
                    .push_metrics(tokio_stream::iter(vec![batch]))
                    .await
                    .map_err(|s| anyhow::anyhow!("{}", s.message()))?;
            }
            next_metrics = now + METRICS_EVERY;
        }
        let wake = next_heartbeat.min(next_inventory).min(next_metrics);
        tokio::time::sleep(wake.saturating_duration_since(Instant::now())).await;
    }
}

async fn renew(dir: &std::path::Path, channel: Channel) -> anyhow::Result<()> {
    let st = store::State::load(dir)?;
    let (csr, key) = multimate_pki::generate_csr(&st.component_id)?;
    let r = RenewalServiceClient::new(channel)
        .renew(RenewRequest { csr_pem: csr })
        .await
        .map_err(|s| anyhow::anyhow!("renewal refused: {}", s.message()))?
        .into_inner();
    store::State::replace_identity(dir, &key, &r.certificate_pem, &r.ca_chain_pem)?;
    tracing::info!("certificate renewed");
    Ok(())
}

fn now_ts() -> prost_types::Timestamp {
    let d = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    prost_types::Timestamp {
        seconds: d.as_secs() as i64,
        nanos: d.subsec_nanos() as i32,
    }
}
