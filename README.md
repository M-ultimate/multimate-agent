<div align="center">

<img src=".github/assets/banner.svg" alt="M-Ultimate Eye of God — AGENT" width="100%">

<img alt="status: v0.1-dev" src="https://img.shields.io/badge/status-v0.1--dev-00ff9c?style=for-the-badge&labelColor=0a0e14"> <img alt="licence: Apache-2.0" src="https://img.shields.io/badge/licence-Apache--2.0-5fafff?style=for-the-badge&labelColor=0a0e14"> <img alt="lang: Rust" src="https://img.shields.io/badge/lang-Rust-30363d?style=for-the-badge&labelColor=0a0e14&logo=rust&logoColor=white"> <a href="https://github.com/M-ultimate/multimate-agent/actions"><img alt="ci" src="https://img.shields.io/github/actions/workflow/status/M-ultimate/multimate-agent/ci.yml?branch=main&style=for-the-badge&labelColor=0a0e14&label=ci"></a>

</div>

# multimate-agent

multimate-agent enrolls a Linux host once with a one-time token, then reports heartbeat, inventory, interfaces and metrics to multimate-server over mutual TLS. It reads `/proc`, `/sys` and `/etc` only, never runs a shell, generates its private key on the machine and refuses a CA whose SHA-256 does not match the fingerprint given with the token.

- [Homepage](https://github.com/M-ultimate) | [Source Code Repository](https://github.com/M-ultimate/multimate-agent) | [Documentation](https://github.com/M-ultimate/multimate-docs) | [Issues](https://github.com/M-ultimate/multimate-agent/issues) | [Edit this page](https://github.com/M-ultimate/multimate-docs/blob/main/tools/readme_kit.py)

## Packages & Binaries

- [multimate-agent](#multimate-agent)
  - [multimate-agent](#multimate-agent-1)

---

## multimate-agent

Linux host agent: enrollment, heartbeat, inventory, metrics, certificate renewal.

**Installed size:** `4.90 MB`  
**How to install:**

```bash
cargo install --locked --git https://github.com/M-ultimate/multimate-agent
sudo cp packaging/systemd/multimate-agent.service /etc/systemd/system/
```

<details>
<summary><b>Dependencies:</b></summary>

- libc6
- libgcc-s1
- systemd (for the hardened unit)

</details>

### multimate-agent

M-Ultimate agent

```console
root@kali:~# multimate-agent -h
M-Ultimate agent

Usage: multimate-agent [OPTIONS] <COMMAND>

Commands:
  enroll  Enroll this machine with a one-time token
  run     Run the agent loop
  facts   Print what the agent would report, without contacting the server
  help    Print this message or the help of the given subcommand(s)

Options:
      --state-dir <STATE_DIR>  Where the key, certificates and state are kept (mode 0700) [env: MULTIMATE_AGENT_STATE=] [default: /var/lib/multimate-agent]
  -h, --help                   Print help
  -V, --version                Print version
```

```console
root@kali:~# multimate-agent enroll -h
Enroll this machine with a one-time token

Usage: multimate-agent enroll [OPTIONS] --server <SERVER> --token <TOKEN> --ca-file <CA_FILE> --ca-fingerprint <CA_FINGERPRINT>

Options:
      --server <SERVER>
          Server host name as written in its certificate
      --enroll-port <ENROLL_PORT>
          [default: 8444]
      --agent-port <AGENT_PORT>
          [default: 8445]
      --token <TOKEN>
          One-time token. Prefer the env var to keep it out of `ps` [env: MULTIMATE_ENROLL_TOKEN]
      --ca-file <CA_FILE>
          CA certificate given with the token
      --ca-fingerprint <CA_FINGERPRINT>
          SHA-256 fingerprint given with the token; the CA file must match it
  -h, --help
          Print help
```

```console
root@kali:~# multimate-agent run -h
Run the agent loop

Usage: multimate-agent run

Options:
  -h, --help  Print help
```

```console
root@kali:~# multimate-agent facts -h
Print what the agent would report, without contacting the server

Usage: multimate-agent facts

Options:
  -h, --help  Print help
```

#### multimate-agent Usage Example

```console
root@kali:~# MULTIMATE_ENROLL_TOKEN=mue_… multimate-agent enroll --server eog.lab --ca-file ca.pem --ca-fingerprint 0000deadbeef
Error: CA fingerprint mismatch: file has 315898f79889ef3adeb614d4dec315805012fe3edebae31452143773d66750fe, token says 0000deadbeef. Refusing to trust it.
```

---

## Ecosystem

| | repository | role |
|---|---|---|
| 🟢 | [`multimate-contracts`](https://github.com/M-ultimate/multimate-contracts) | Single source of truth for every interface |
| 🟢 | [`multimate-core`](https://github.com/M-ultimate/multimate-core) | Control plane: PKI, mTLS, RBAC, hash-chained audit |
| ◀ | [`multimate-agent`](https://github.com/M-ultimate/multimate-agent) | Zero-shell Linux agent over mutual TLS |
| 🟢 | [`multimate-collector`](https://github.com/M-ultimate/multimate-collector) | Agentless SNMPv3, Syslog and LLDP collection |
| 🟢 | [`multimate-console`](https://github.com/M-ultimate/multimate-console) | Web command center |
| 🟢 | [`multimate-cli`](https://github.com/M-ultimate/multimate-cli) | Command line for operators |
| 🟢 | [`multimate-plugin-sdk`](https://github.com/M-ultimate/multimate-plugin-sdk) | Build, sign and verify plugins |
| 🟢 | [`multimate-plugins-community`](https://github.com/M-ultimate/multimate-plugins-community) | Community plugins and examples |
| 🟢 | [`multimate-docs`](https://github.com/M-ultimate/multimate-docs) | Specification, decisions, diagrams |
| 🟢 | [`multimate-deployment`](https://github.com/M-ultimate/multimate-deployment) | Install, lab and end-to-end test |

## Responsible use

> [!WARNING]
> M-Ultimate Eye of God is a **governance and administration platform for infrastructure you own or are explicitly authorised to manage**. Discovery only targets declared ranges; every action is authenticated, approved and recorded in a hash-chained audit log. Using it against systems without authorisation is illegal and outside the scope of this project.

## Contributing

```text
[1] read CONTRIBUTING.md        [2] make check must pass
[3] sign the CLA (bot asks)    [4] vulnerabilities → SECURITY.md, never public issues
```

<div align="center"><sub><code>M-ULTIMATE // EYE OF GOD</code> · Apache-2.0 · <a href="https://github.com/M-ultimate">github.com/M-ultimate</a></sub></div>
