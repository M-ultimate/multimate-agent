//! Host facts read from /proc, /sys and /etc. No external command is run.

use std::fs;

use multimate_proto::common::v1::{
    asset_identifier, AssetFacts, AssetIdentifier, AssetKind, NetworkInterface,
};

fn read_trim(path: &str) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
}

fn os_release() -> (String, String) {
    let text = fs::read_to_string("/etc/os-release").unwrap_or_default();
    let get = |key: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(&format!("{key}=")))
            .map(|v| v.trim_matches('"').to_owned())
            .unwrap_or_default()
    };
    (get("NAME"), get("VERSION_ID"))
}

fn is_virtual() -> bool {
    let product = read_trim("/sys/class/dmi/id/product_name")
        .unwrap_or_default()
        .to_lowercase();
    let vendor = read_trim("/sys/class/dmi/id/sys_vendor")
        .unwrap_or_default()
        .to_lowercase();
    [
        "kvm",
        "qemu",
        "vmware",
        "virtualbox",
        "hyper-v",
        "xen",
        "bochs",
    ]
    .iter()
    .any(|v| product.contains(v) || vendor.contains(v))
}

pub fn collect() -> AssetFacts {
    let hostname = read_trim("/proc/sys/kernel/hostname").unwrap_or_else(|| "unknown".into());
    let (os_name, os_version) = os_release();
    let mut identifiers = Vec::new();
    if let Some(id) = read_trim("/etc/machine-id") {
        identifiers.push(AssetIdentifier {
            kind: asset_identifier::Kind::MachineId as i32,
            value: id,
        });
    }
    if let Some(serial) = read_trim("/sys/class/dmi/id/product_serial") {
        identifiers.push(AssetIdentifier {
            kind: asset_identifier::Kind::Serial as i32,
            value: serial,
        });
    }
    for i in interfaces() {
        if !i.mac.is_empty() && i.mac != "00:00:00:00:00:00" {
            identifiers.push(AssetIdentifier {
                kind: asset_identifier::Kind::Mac as i32,
                value: i.mac,
            });
        }
    }
    let mut attributes = std::collections::HashMap::new();
    if let Some(k) = read_trim("/proc/sys/kernel/osrelease") {
        attributes.insert("kernel.release".into(), k);
    }
    if let Some(cpus) = fs::read_to_string("/proc/cpuinfo")
        .ok()
        .map(|c| c.matches("processor\t:").count())
    {
        attributes.insert("host.cpu_count".into(), cpus.to_string());
    }
    AssetFacts {
        kind: if is_virtual() {
            AssetKind::VirtualMachine
        } else {
            AssetKind::Server
        } as i32,
        hostname,
        identifiers,
        os_name,
        os_version,
        architecture: std::env::consts::ARCH.into(),
        attributes,
    }
}

pub fn interfaces() -> Vec<NetworkInterface> {
    let Ok(entries) = fs::read_dir("/sys/class/net") else {
        return vec![];
    };
    let mut out: Vec<NetworkInterface> = entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            if name == "lo" {
                return None;
            }
            let base = format!("/sys/class/net/{name}");
            let rd = |f: &str| read_trim(&format!("{base}/{f}"));
            let speed_mbps: i64 = rd("speed").and_then(|s| s.parse().ok()).unwrap_or(0);
            let flags = rd("flags")
                .and_then(|f| u32::from_str_radix(f.trim_start_matches("0x"), 16).ok())
                .unwrap_or(0);
            Some(NetworkInterface {
                if_index: rd("ifindex").and_then(|s| s.parse().ok()).unwrap_or(0),
                name,
                mac: rd("address").unwrap_or_default(),
                speed_bps: if speed_mbps > 0 {
                    speed_mbps as u64 * 1_000_000
                } else {
                    0
                },
                admin_up: flags & 0x1 != 0,
                oper_up: rd("operstate").as_deref() == Some("up"),
                vlan_id: 0,
                ip_addresses: vec![],
            })
        })
        .collect();
    out.sort_by_key(|i| i.if_index);
    out
}
