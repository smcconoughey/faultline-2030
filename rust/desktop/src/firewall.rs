//! Windows Defender Firewall: check whether this copy of the game may take
//! incoming connections, and add the rule (with one UAC prompt) when not.
//!
//! Internet games through the match service don't need the rule: hole
//! punching and the relay only ever answer traffic the game started. Direct
//! connections (LAN, router port, port forward) do. Windows asks the first
//! time the game listens; a player who clicked Cancel, or allowed private
//! networks only, gets a silent block rule. "Allow" here removes every
//! inbound rule Windows made for this program and adds one allow rule for
//! all network profiles.

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Rule {
    /// Not Windows, or nothing to check.
    #[default]
    NotNeeded,
    Checking,
    Allowed,
    /// Some inbound traffic is blocked (no rule, a block rule, or not on
    /// every network profile).
    Blocked(String),
    Unknown(String),
}

impl Rule {
    pub fn describe(&self) -> String {
        match self {
            Rule::NotNeeded => String::new(),
            Rule::Checking => "Windows Firewall: checking…".into(),
            Rule::Allowed => "Windows Firewall: Faultline may accept incoming games.".into(),
            Rule::Blocked(why) => format!("Windows Firewall: {why}. Internet games still connect; players on your network may not."),
            Rule::Unknown(why) => format!("Windows Firewall: could not check ({why})."),
        }
    }
    pub fn can_fix(&self) -> bool {
        matches!(self, Rule::Blocked(_) | Rule::Unknown(_))
    }
}

#[cfg(windows)]
mod imp {
    use super::Rule;
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    const NO_WINDOW: u32 = 0x0800_0000;

    fn exe() -> Result<String, String> {
        std::env::current_exe()
            .map_err(|e| e.to_string())
            .map(|p| p.to_string_lossy().trim_start_matches(r"\\?\").to_owned())
    }

    fn ps_quote(s: &str) -> String {
        format!("'{}'", s.replace('\'', "''"))
    }

    /// PowerShell's -EncodedCommand: UTF-16LE, base64.
    pub fn encode(script: &str) -> String {
        const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let bytes: Vec<u8> = script
            .encode_utf16()
            .flat_map(|u| u.to_le_bytes())
            .collect();
        let mut out = String::new();
        for c in bytes.chunks(3) {
            let n = (u32::from(c[0]) << 16)
                | (u32::from(*c.get(1).unwrap_or(&0)) << 8)
                | u32::from(*c.get(2).unwrap_or(&0));
            for i in 0..4 {
                if i <= c.len() {
                    out.push(T[((n >> (18 - 6 * i)) & 63) as usize] as char);
                } else {
                    out.push('=');
                }
            }
        }
        out
    }

    fn powershell(script: &str) -> Result<String, String> {
        let out = Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-EncodedCommand",
                &encode(script),
            ])
            .creation_flags(NO_WINDOW)
            .output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr)
                .lines()
                .next()
                .unwrap_or("PowerShell failed")
                .to_owned());
        }
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    }

    pub fn check() -> Rule {
        let exe = match exe() {
            Ok(e) => e,
            Err(e) => return Rule::Unknown(e),
        };
        // Enum names (Allow/Block, Inbound) don't depend on the Windows language.
        let script = format!(
            "$ErrorActionPreference='Stop'; \
             $r = Get-NetFirewallApplicationFilter -Program {} -PolicyStore ActiveStore -ErrorAction SilentlyContinue | Get-NetFirewallRule | Where-Object {{ $_.Enabled -eq 'True' -and $_.Direction -eq 'Inbound' }}; \
             foreach ($x in $r) {{ '{{0}}|{{1}}' -f $x.Action, $x.Profile }}",
            ps_quote(&exe)
        );
        let text = match powershell(&script) {
            Ok(t) => t,
            Err(e) => return Rule::Unknown(e),
        };
        let mut allow_profiles: Vec<String> = Vec::new();
        let mut blocked = false;
        for line in text.lines() {
            let Some((action, profile)) = line.trim().split_once('|') else {
                continue;
            };
            if action == "Block" {
                blocked = true;
            } else if action == "Allow" {
                allow_profiles.push(profile.to_owned());
            }
        }
        if blocked {
            return Rule::Blocked("a rule blocks Faultline".into());
        }
        let covers = |p: &str| allow_profiles.iter().any(|a| a == "Any" || a.contains(p));
        if allow_profiles.is_empty() {
            Rule::Blocked("Faultline is not allowed yet".into())
        } else if !(covers("Private") && covers("Public") && covers("Domain")) {
            Rule::Blocked("Faultline is allowed on some networks only".into())
        } else {
            Rule::Allowed
        }
    }

    pub fn allow() -> Result<(), String> {
        let exe = exe()?;
        let q = ps_quote(&exe);
        // Runs elevated: drop the rules Windows made for this exe, add ours.
        let inner = format!(
            "Get-NetFirewallApplicationFilter -Program {q} -ErrorAction SilentlyContinue | Get-NetFirewallRule | Where-Object {{ $_.Direction -eq 'Inbound' }} | Remove-NetFirewallRule; \
             New-NetFirewallRule -DisplayName 'Faultline 2030' -Description 'Faultline 2030 multiplayer games' -Direction Inbound -Action Allow -Program {q} -Profile Any | Out-Null"
        );
        let outer = format!(
            "$p = Start-Process powershell -Verb RunAs -Wait -PassThru -WindowStyle Hidden -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-EncodedCommand','{}'; exit $p.ExitCode",
            encode(&inner)
        );
        powershell(&outer).map(|_| ()).map_err(|e| {
            if e.contains("canceled") || e.contains("cancelled") {
                "the Windows prompt was declined".into()
            } else {
                e
            }
        })
    }
}

#[cfg(not(windows))]
mod imp {
    use super::Rule;
    pub fn check() -> Rule {
        Rule::NotNeeded
    }
    pub fn allow() -> Result<(), String> {
        Ok(())
    }
}

/// Check off the UI thread; poll the receiver.
pub fn check_async() -> std::sync::mpsc::Receiver<Rule> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(imp::check());
    });
    rx
}

/// Ask Windows (one UAC prompt) to allow incoming games, then check again.
pub fn allow_async() -> std::sync::mpsc::Receiver<Rule> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let rule = match imp::allow() {
            Ok(()) => imp::check(),
            Err(e) => Rule::Unknown(e),
        };
        let _ = tx.send(rule);
    });
    rx
}

#[cfg(all(test, windows))]
mod tests {
    #[test]
    fn encoded_commands_are_utf16_base64() {
        assert_eq!(super::imp::encode("ab"), "YQBiAA==");
    }
}
