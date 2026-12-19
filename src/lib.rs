// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SshTunnel {
    pub name: String,
    pub remote_host: String,
    pub local_port: u16,
    pub remote_port: u16,
    pub is_active: bool,
    pub direction: ForwardDirection,
    pub bind_address: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForwardDirection {
    /// -L: local port forwarded to remote
    Local,
    /// -R: remote port forwarded to local
    Remote,
    /// -D: dynamic SOCKS
    Dynamic,
}

impl ForwardDirection {
    pub fn flag(&self) -> &'static str {
        match self {
            ForwardDirection::Local => "-L",
            ForwardDirection::Remote => "-R",
            ForwardDirection::Dynamic => "-D",
        }
    }
}

#[derive(Debug, Default)]
pub struct PortForwardManager {
    tunnels: Vec<SshTunnel>,
}

/// Parse `ssh -L/-R/-D` style args into tunnels.
/// Spec forms: `[bind:]port:host:port` for L/R, `port` or
/// `[bind:]port` for D.
pub fn parse_forward_spec(
    spec: &str,
    direction: ForwardDirection,
) -> Option<(u16, u16, String, String)> {
    // returns (local_port, remote_port, bind, remote_host)
    let parts: Vec<&str> = spec.split(':').collect();
    match direction {
        ForwardDirection::Dynamic => {
            let port: u16 = parts.last()?.parse().ok()?;
            Some((port, 0, String::new(), String::new()))
        }
        _ => {
            if parts.len() < 3 {
                return None;
            }
            // [bind:]lport:host:rport  OR  lport:host:rport
            let (bind, lport_s, host, rport_s) = if parts.len() >= 4 {
                (parts[0].to_string(), parts[1], parts[2], parts[3])
            } else {
                (String::new(), parts[0], parts[1], parts[2])
            };
            let lport: u16 = lport_s.parse().ok()?;
            let rport: u16 = rport_s.parse().ok()?;
            Some((lport, rport, bind, host.to_string()))
        }
    }
}

/// Parse ssh_config directives: LocalForward/RemoteForward/DynamicForward
/// lines plus optional `Host` context ignored here.
pub fn parse_ssh_config(text: &str) -> Vec<(ForwardDirection, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        let mut it = t.splitn(2, char::is_whitespace);
        let key = it.next().unwrap_or("");
        let val = it.next().unwrap_or("").trim();
        let dir = match key {
            "LocalForward" => ForwardDirection::Local,
            "RemoteForward" => ForwardDirection::Remote,
            "DynamicForward" => ForwardDirection::Dynamic,
            _ => continue,
        };
        out.push((dir, val.to_string()));
    }
    out
}

/// Parse `ssh` argv for -L/-R/-D/-l etc, returning forward specs.
pub fn parse_ssh_args(args: &[String]) -> Vec<(ForwardDirection, String)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        for (flag, dir) in [
            ("-L", ForwardDirection::Local),
            ("-R", ForwardDirection::Remote),
            ("-D", ForwardDirection::Dynamic),
        ] {
            if a == flag {
                if let Some(spec) = args.get(i + 1) {
                    out.push((dir, spec.clone()));
                    i += 1;
                }
            } else if let Some(rest) = a.strip_prefix(flag) {
                if !rest.is_empty() {
                    out.push((dir, rest.to_string()));
                }
            }
        }
        i += 1;
    }
    out
}

/// Ports already bound locally (from `ss -tln` parse).
pub fn bound_ports(ss_output: &str) -> Vec<u16> {
    let mut out = Vec::new();
    for line in ss_output.lines().skip(1) {
        // Local Address:Port column e.g. "127.0.0.1:8080" or "*:22"
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.is_empty() {
            continue;
        }
        // local address column is the first token containing ':'
        for col in &cols {
            if let Some((_, port)) = col.rsplit_once(':') {
                if let Ok(p) = port.parse::<u16>() {
                    out.push(p);
                    break;
                }
            }
        }
    }
    out
}

impl PortForwardManager {
    pub fn new() -> Self {
        Self {
            tunnels: Vec::new(),
        }
    }

    pub fn create_tunnel(&mut self, name: &str, r_host: &str, l_port: u16, r_port: u16) {
        self.tunnels.push(SshTunnel {
            name: name.into(),
            remote_host: r_host.into(),
            local_port: l_port,
            remote_port: r_port,
            is_active: false,
            direction: ForwardDirection::Local,
            bind_address: "127.0.0.1".into(),
        });
    }

    pub fn add_tunnel(&mut self, mut t: SshTunnel) {
        t.is_active = false;
        self.tunnels.push(t);
    }

    pub fn tunnels(&self) -> &[SshTunnel] {
        &self.tunnels
    }

    pub fn start_tunnel(&mut self, name: &str) -> bool {
        let Some(t) = self.tunnels.iter().find(|t| t.name == name) else {
            return false;
        };
        let (lp, rp) = (t.local_port, t.remote_port);
        // refuse if another active tunnel conflicts on ports
        if self
            .tunnels
            .iter()
            .any(|o| o.name != name && o.is_active && (o.local_port == lp || o.remote_port == rp))
        {
            return false;
        }
        if let Some(t) = self.tunnels.iter_mut().find(|t| t.name == name) {
            t.is_active = true;
        }
        true
    }

    pub fn stop_tunnel(&mut self, name: &str) -> bool {
        if let Some(t) = self.tunnels.iter_mut().find(|t| t.name == name) {
            t.is_active = false;
            true
        } else {
            false
        }
    }

    /// Validate all tunnels: port conflicts among themselves.
    pub fn conflicts(&self) -> Vec<String> {
        let mut out = Vec::new();
        for i in 0..self.tunnels.len() {
            for j in i + 1..self.tunnels.len() {
                let (a, b) = (&self.tunnels[i], &self.tunnels[j]);
                if a.local_port == b.local_port {
                    out.push(format!(
                        "local port {} shared by {} and {}",
                        a.local_port, a.name, b.name
                    ));
                }
                if a.remote_port == b.remote_port && a.remote_host == b.remote_host {
                    out.push(format!(
                        "remote {}:{} shared by {} and {}",
                        a.remote_host, a.remote_port, a.name, b.name
                    ));
                }
            }
        }
        out
    }

    /// ssh command line to establish a tunnel.
    pub fn ssh_command(&self, name: &str, user_host: &str) -> Option<String> {
        let t = self.tunnels.iter().find(|t| t.name == name)?;
        let spec = match t.direction {
            ForwardDirection::Dynamic => format!("{}", t.local_port),
            _ => {
                let bind = if t.bind_address.is_empty() {
                    String::new()
                } else {
                    format!("{}:", t.bind_address)
                };
                format!(
                    "{}{}:{}:{}",
                    bind, t.local_port, t.remote_host, t.remote_port
                )
            }
        };
        Some(format!(
            "ssh -N {} {} {}@{}",
            t.direction.flag(),
            spec,
            user_host.split('@').next().unwrap_or(""),
            user_host.split('@').nth(1).unwrap_or(user_host)
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_port_forward_manager_aaa() {
        // Arrange
        let mut mgr = PortForwardManager::new();
        mgr.create_tunnel("dev-db", "db.internal", 5432, 5432);
        // Act
        let started = mgr.start_tunnel("dev-db");
        // Assert
        assert!(started);
    }
}

#[cfg(test)]
mod extra_tests {
    use super::*;

    #[test]
    fn parses_specs() {
        let (l, r, b, h) =
            parse_forward_spec("8080:db.internal:5432", ForwardDirection::Local).unwrap();
        assert_eq!((l, r), (8080, 5432));
        assert_eq!(h, "db.internal");
        assert!(b.is_empty());
        let (l2, _, b2, _) =
            parse_forward_spec("0.0.0.0:9090:web:80", ForwardDirection::Local).unwrap();
        assert_eq!(l2, 9090);
        assert_eq!(b2, "0.0.0.0");
        assert_eq!(
            parse_forward_spec("1080", ForwardDirection::Dynamic)
                .unwrap()
                .0,
            1080
        );
    }

    #[test]
    fn parses_config_and_args() {
        let cfg = "Host bastion\n  LocalForward 8080 db:5432\n  DynamicForward 1080\n";
        let fwd = parse_ssh_config(cfg);
        assert_eq!(fwd.len(), 2);
        assert_eq!(fwd[0].0, ForwardDirection::Local);
        let args = vec![
            "ssh".into(),
            "-L".into(),
            "9090:web:80".into(),
            "-N".into(),
            "host".into(),
        ];
        assert_eq!(parse_ssh_args(&args).len(), 1);
    }

    #[test]
    fn bound_ports_parse() {
        let ss = "State  Recv-Q Send-Q Local Address:Port Peer Address:Port\nLISTEN 0 128 127.0.0.1:8080 0.0.0.0:*\n";
        assert_eq!(bound_ports(ss), vec![8080]);
    }

    #[test]
    fn port_conflict() {
        let mut m = PortForwardManager::new();
        m.create_tunnel("a", "h1", 8080, 80);
        m.create_tunnel("b", "h2", 8080, 81);
        assert!(!m.conflicts().is_empty());
    }
}
