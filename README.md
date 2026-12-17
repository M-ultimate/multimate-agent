# multimate-agent

Linux agent of **M-Ultimate Eye of God**. It enrolls once with a one-time token, then reports
heartbeat, inventory, interfaces and metrics to `multimate-core` over **mutual TLS**.

- Reads `/proc`, `/sys` and `/etc` only; runs no shell and no external command.
- The private key is generated on the machine (0600) and never leaves it.
- It refuses a CA whose SHA-256 differs from the fingerprint given with the token.
- Predefined, server-signed actions arrive in milestone M3; free-form commands never will.

```bash
MULTIMATE_ENROLL_TOKEN=<token> multimate-agent enroll --server <host> \
    --ca-file multimate-ca.pem --ca-fingerprint <sha256>
multimate-agent run                 # or: systemctl enable --now multimate-agent
multimate-agent facts               # what would be reported, offline
```

Hardened unit: [`packaging/systemd/multimate-agent.service`](packaging/systemd/multimate-agent.service).
Depends on `multimate-contracts` (protos) and `multimate-core` (crate `multimate-pki`). Licence: Apache-2.0.
