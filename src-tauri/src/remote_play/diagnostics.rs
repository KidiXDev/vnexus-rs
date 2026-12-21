use crate::models::{
    RemotePlayCheckStatus, RemotePlayConfig, RemotePlayDiagnosticCheck,
    RemotePlayDiagnosticVerdict, RemotePlayDiagnostics, RemotePlayStatus, StreamState,
};
use std::net::{SocketAddr, TcpStream};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const DIAGNOSTIC_TCP_TIMEOUT: Duration = Duration::from_millis(800);

pub(super) fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs())
}

pub(super) fn probe_local_tcp(port: u16) -> Option<f64> {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let started = Instant::now();
    TcpStream::connect_timeout(&addr, DIAGNOSTIC_TCP_TIMEOUT).ok()?;
    let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
    Some((elapsed_ms * 10.0).round() / 10.0)
}

fn check(
    id: &str,
    label: &str,
    status: RemotePlayCheckStatus,
    detail: impl Into<String>,
) -> RemotePlayDiagnosticCheck {
    RemotePlayDiagnosticCheck {
        id: id.into(),
        label: label.into(),
        status,
        detail: detail.into(),
    }
}

pub(super) fn build(
    config: &RemotePlayConfig,
    status: Option<&RemotePlayStatus>,
    host_error: Option<&str>,
    paired_count: Option<usize>,
    tcp_rtt_ms: Option<f64>,
    checked_at_unix: u64,
) -> RemotePlayDiagnostics {
    if !config.enabled {
        return RemotePlayDiagnostics {
            verdict: RemotePlayDiagnosticVerdict::Attention,
            summary: "Turn on Remote Play to start the host listener and run network checks."
                .into(),
            checked_at_unix,
            local_rtt_ms: None,
            checks: vec![check(
                "host",
                "Host Engine",
                RemotePlayCheckStatus::Warn,
                "Remote Play is disabled in settings.",
            )],
        };
    }

    let mut checks = Vec::new();
    let Some(status) = status else {
        checks.push(check(
            "host",
            "Host Engine",
            RemotePlayCheckStatus::Fail,
            host_error.unwrap_or("Xenon host sidecar is unavailable."),
        ));
        return RemotePlayDiagnostics {
            verdict: RemotePlayDiagnosticVerdict::Issue,
            summary: "Remote Play host could not be reached. Check logs for details.".into(),
            checked_at_unix,
            local_rtt_ms: None,
            checks,
        };
    };

    let host_check = match status.state {
        StreamState::Streaming => check(
            "host",
            "Host Engine",
            RemotePlayCheckStatus::Pass,
            format!(
                "Streaming active{}.",
                status
                    .encoder
                    .as_deref()
                    .filter(|name| !name.is_empty())
                    .map(|name| format!(" ({name})"))
                    .unwrap_or_default()
            ),
        ),
        StreamState::Listening | StreamState::Waiting => check(
            "host",
            "Host Engine",
            RemotePlayCheckStatus::Pass,
            "Xenon host is online and listening for connections.",
        ),
        StreamState::Failed => check(
            "host",
            "Host Engine",
            RemotePlayCheckStatus::Fail,
            status
                .failure
                .as_deref()
                .or(status.last_error.as_deref())
                .unwrap_or("The last stream attempt failed."),
        ),
        StreamState::Idle => check(
            "host",
            "Host Engine",
            RemotePlayCheckStatus::Warn,
            "Host started, waiting to enter listening state.",
        ),
    };
    checks.push(host_check);

    let active_port = status.port.unwrap_or(config.port);
    let tcp_check = match tcp_rtt_ms {
        Some(rtt) => check(
            "tcp",
            "TCP Stream Port",
            RemotePlayCheckStatus::Pass,
            format!("Port {active_port} responded locally in {rtt:.1} ms."),
        ),
        None => check(
            "tcp",
            "TCP Stream Port",
            RemotePlayCheckStatus::Fail,
            format!(
                "Port {active_port} did not accept a local probe. Another app may be using it."
            ),
        ),
    };
    checks.push(tcp_check);

    let lan_check = match status.address.as_deref() {
        Some(ip) if !ip.is_empty() && !ip.starts_with("127.") => check(
            "lan",
            "LAN Network",
            RemotePlayCheckStatus::Pass,
            format!("Reachable on local network at {ip}:{active_port}."),
        ),
        _ => check(
            "lan",
            "LAN Network",
            RemotePlayCheckStatus::Warn,
            "No local LAN IPv4 address detected. Connect this PC to Wi-Fi or Ethernet.",
        ),
    };
    checks.push(lan_check);

    let discovery_check = if !config.discovery {
        check(
            "discovery",
            "LAN Discovery",
            RemotePlayCheckStatus::Warn,
            "Auto-discovery is off. Phones must connect via QR code or manual IP.",
        )
    } else if let Some(port) = status.discovery_port {
        check(
            "discovery",
            "LAN Discovery",
            RemotePlayCheckStatus::Pass,
            format!("Broadcasting on UDP port {port} for automatic discovery."),
        )
    } else {
        check(
            "discovery",
            "LAN Discovery",
            RemotePlayCheckStatus::Warn,
            "UDP discovery beacon could not bind. QR code and manual IP still work.",
        )
    };
    checks.push(discovery_check);

    let devices_check = match paired_count {
        Some(0) => check(
            "devices",
            "Paired Devices",
            RemotePlayCheckStatus::Warn,
            "No Android devices paired yet. Click Pair Device to link VNexus Play.",
        ),
        Some(count) => check(
            "devices",
            "Paired Devices",
            RemotePlayCheckStatus::Pass,
            format!(
                "{count} paired {} authorized for encrypted sessions.",
                if count == 1 { "device" } else { "devices" }
            ),
        ),
        None => check(
            "devices",
            "Paired Devices",
            RemotePlayCheckStatus::Warn,
            "Paired device list could not be verified.",
        ),
    };
    checks.push(devices_check);

    let has_fail = checks
        .iter()
        .any(|item| item.status == RemotePlayCheckStatus::Fail);
    let has_warn = checks
        .iter()
        .any(|item| item.status == RemotePlayCheckStatus::Warn);

    let (verdict, summary) = if has_fail {
        (
            RemotePlayDiagnosticVerdict::Issue,
            "One or more host checks failed. Review the items below or try a different port."
                .into(),
        )
    } else if has_warn {
        (
            RemotePlayDiagnosticVerdict::Attention,
            "Host is reachable, with optional items to finish before streaming.".into(),
        )
    } else {
        (
            RemotePlayDiagnosticVerdict::Ready,
            "Host is healthy and ready. Ensure Windows Firewall allows this PC on your Wi-Fi."
                .into(),
        )
    };

    RemotePlayDiagnostics {
        verdict,
        summary,
        checked_at_unix,
        local_rtt_ms: tcp_rtt_ms,
        checks,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_diagnostics_verdicts() {
        let mut config = RemotePlayConfig {
            enabled: true,
            ..RemotePlayConfig::default()
        };
        let healthy = RemotePlayStatus {
            state: StreamState::Listening,
            address: Some("192.168.1.25".into()),
            port: Some(48010),
            discovery_port: Some(48011),
            ..RemotePlayStatus::default()
        };

        let ready = build(&config, Some(&healthy), None, Some(1), Some(0.6), 100);
        assert_eq!(ready.verdict, RemotePlayDiagnosticVerdict::Ready);
        assert_eq!(ready.local_rtt_ms, Some(0.6));

        let unpaired = build(&config, Some(&healthy), None, Some(0), Some(0.6), 100);
        assert_eq!(unpaired.verdict, RemotePlayDiagnosticVerdict::Attention);

        let unreachable = build(&config, Some(&healthy), None, Some(1), None, 100);
        assert_eq!(unreachable.verdict, RemotePlayDiagnosticVerdict::Issue);

        config.enabled = false;
        let disabled = build(&config, None, None, None, None, 100);
        assert_eq!(disabled.verdict, RemotePlayDiagnosticVerdict::Attention);
    }
}
