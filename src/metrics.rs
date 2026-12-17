//! Basic host metrics from /proc. Names follow `<area>.<measure>_<unit>`.

use std::collections::HashMap;
use std::fs;

use multimate_proto::common::v1::Metric;

pub struct Sampler {
    last_cpu: Option<(u64, u64)>, // (busy, total) jiffies
}

impl Sampler {
    pub fn new() -> Self {
        Self { last_cpu: None }
    }

    pub fn sample(&mut self) -> Vec<Metric> {
        let now = super::now_ts();
        let mut out = Vec::new();
        let mut push = |name: &str, value: f64| {
            out.push(Metric {
                name: name.into(),
                value,
                labels: HashMap::new(),
                time: Some(now),
            });
        };

        if let Some((busy, total)) = cpu_jiffies() {
            if let Some((pb, pt)) = self.last_cpu {
                let dt = total.saturating_sub(pt);
                if dt > 0 {
                    push(
                        "cpu.usage_ratio",
                        busy.saturating_sub(pb) as f64 / dt as f64,
                    );
                }
            }
            self.last_cpu = Some((busy, total));
        }
        if let Some(mem) = meminfo() {
            if let (Some(total), Some(avail)) = (mem.get("MemTotal"), mem.get("MemAvailable")) {
                push("memory.total_bytes", (*total * 1024) as f64);
                push(
                    "memory.used_ratio",
                    1.0 - (*avail as f64 / (*total).max(1) as f64),
                );
            }
        }
        if let Ok(load) = fs::read_to_string("/proc/loadavg") {
            if let Some(l1) = load
                .split_whitespace()
                .next()
                .and_then(|v| v.parse::<f64>().ok())
            {
                push("system.load1", l1);
            }
        }
        if let Ok(up) = fs::read_to_string("/proc/uptime") {
            if let Some(s) = up
                .split_whitespace()
                .next()
                .and_then(|v| v.parse::<f64>().ok())
            {
                push("system.uptime_seconds", s);
            }
        }
        out
    }
}

fn cpu_jiffies() -> Option<(u64, u64)> {
    let stat = fs::read_to_string("/proc/stat").ok()?;
    let line = stat.lines().next()?.strip_prefix("cpu ")?;
    let v: Vec<u64> = line
        .split_whitespace()
        .filter_map(|x| x.parse().ok())
        .collect();
    if v.len() < 5 {
        return None;
    }
    let idle = v[3] + v.get(4).copied().unwrap_or(0); // idle + iowait
    let total: u64 = v.iter().take(8).sum();
    Some((total - idle, total))
}

fn meminfo() -> Option<HashMap<String, u64>> {
    let text = fs::read_to_string("/proc/meminfo").ok()?;
    Some(
        text.lines()
            .filter_map(|l| {
                let (k, rest) = l.split_once(':')?;
                Some((k.to_owned(), rest.split_whitespace().next()?.parse().ok()?))
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn second_sample_has_cpu() {
        let mut s = super::Sampler::new();
        let first = s.sample();
        assert!(first.iter().all(|m| m.name != "cpu.usage_ratio"));
        std::thread::sleep(std::time::Duration::from_millis(50));
        let second = s.sample();
        let cpu = second
            .iter()
            .find(|m| m.name == "cpu.usage_ratio")
            .expect("cpu metric");
        assert!((0.0..=1.0).contains(&cpu.value));
    }
}
