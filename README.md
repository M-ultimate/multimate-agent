<div align="center">

<img src=".github/assets/banner.svg" alt="M-Ultimate Eye of God — AGENT" width="100%">

<img alt="status v0.1-dev" src="https://img.shields.io/badge/status-v0.1--dev-00ff9c?style=for-the-badge&labelColor=0a0e14"> <img alt="licence Apache--2.0" src="https://img.shields.io/badge/licence-Apache--2.0-5fafff?style=for-the-badge&labelColor=0a0e14"> <img alt="lang Rust" src="https://img.shields.io/badge/lang-Rust-30363d?style=for-the-badge&labelColor=0a0e14&logo=rust&logoColor=white"> <a href="https://github.com/M-ultimate/multimate-agent/actions"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/M-ultimate/multimate-agent/ci.yml?branch=main&style=for-the-badge&labelColor=0a0e14&label=ci"></a>

**`multimate-agent`** · Zero-shell Linux agent over mutual TLS

</div>

---

```console
┌──(root㉿eog)-[~/multimate-agent]
└─# multimate-agent run
[*] agent starting  id=01a282a6-4428…
[+] mTLS session established  localhost:8445
[+] heartbeat ok (next in 30s)
[+] inventory sent: 3 interfaces
[+] metrics pushed: 5 series
```

## ⟦ about ⟧

Enrolls once with a one-time token, then reports heartbeat, inventory and metrics. It reads `/proc`, `/sys` and `/etc` only and never runs a shell.

## ⟦ features ⟧

| | |
|---|---|
| **`Enrollment`** | Key generated on the machine (0600), CA fingerprint checked before first contact |
| **`Telemetry`** | CPU, memory, load, uptime, interfaces, machine-id, OS facts |
| **`Renewal`** | Certificate renewed automatically before expiry |
| **`Revocation`** | Stops cleanly when the server revokes its certificate |
| **`Hardening`** | systemd unit with DynamicUser, ProtectSystem=strict, no capabilities |
| **`Actions`** | Only predefined, server-signed actions (milestone M3); never free-form commands |

## ⟦ install ⟧

```bash
git clone https://github.com/M-ultimate/multimate-agent && cd multimate-agent
cargo build --release && sudo install target/release/multimate-agent /usr/local/bin/
```

## ⟦ usage ⟧

**[+]** Enroll

```bash
MULTIMATE_ENROLL_TOKEN=… multimate-agent enroll --server <host> --ca-file ca.pem --ca-fingerprint <sha256>
```

**[+]** Run

```bash
multimate-agent run
```

**[+]** Install as a service

```bash
sudo cp packaging/systemd/multimate-agent.service /etc/systemd/system/ && sudo systemctl enable --now multimate-agent
```

**[+]** Inspect what would be sent

```bash
multimate-agent facts
```

## ⟦ layout ⟧

```text
src/main.rs     enroll / run / facts
src/facts.rs    /proc, /sys, /etc
src/metrics.rs  samplers
src/store.rs    key and certificate storage
packaging/systemd/
```

> [!NOTE]
> Linux x86_64 and arm64. Windows lands in v0.2.

## ⟦ ecosystem ⟧

| repo | role | |
|---|---|---|
| 🟢 [`multimate-contracts`](https://github.com/M-ultimate/multimate-contracts) | Single source of truth for every interface |  |
| 🟢 [`multimate-core`](https://github.com/M-ultimate/multimate-core) | Control plane: PKI, mTLS, RBAC, hash-chained audit |  |
| 🟢 [`multimate-agent`](https://github.com/M-ultimate/multimate-agent) | Zero-shell Linux agent over mutual TLS |  ◀ you are here |
| 🟢 [`multimate-collector`](https://github.com/M-ultimate/multimate-collector) | Agentless SNMPv3, Syslog and LLDP collection |  |
| 🟢 [`multimate-console`](https://github.com/M-ultimate/multimate-console) | Web command center |  |
| 🟢 [`multimate-cli`](https://github.com/M-ultimate/multimate-cli) | Command line for operators |  |
| 🟢 [`multimate-plugin-sdk`](https://github.com/M-ultimate/multimate-plugin-sdk) | Build, sign and verify plugins |  |
| 🟢 [`multimate-plugins-community`](https://github.com/M-ultimate/multimate-plugins-community) | Community plugins and examples |  |
| 🟢 [`multimate-docs`](https://github.com/M-ultimate/multimate-docs) | Specification, decisions, diagrams |  |
| 🟢 [`multimate-deployment`](https://github.com/M-ultimate/multimate-deployment) | Install, lab and end-to-end test |  |

## ⟦ responsible use ⟧

> [!WARNING]
> M-Ultimate Eye of God is a **governance and administration platform for infrastructure you own or are explicitly authorised to manage**. Discovery only targets declared ranges, every action is authenticated, approved and recorded in a hash-chained audit log. Using it against systems without authorisation is illegal and outside the scope of this project.

## ⟦ contribute ⟧

```text
[1] read CONTRIBUTING.md        [2] make check must pass
[3] sign the CLA (bot asks)    [4] security issues → SECURITY.md, never public issues
```

<div align="center">

<sub><code>M-ULTIMATE // EYE OF GOD</code> · Apache-2.0 · <a href="https://github.com/M-ultimate">github.com/M-ultimate</a></sub>

</div>
