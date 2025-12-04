use std::{fs, io};
use std::process::Command;

pub struct PortRedirect {
    pub mode: RedirectMode,
    pub src_ip: String,
    pub src_port: i16,
    pub dst_ip: String,
    pub dst_port: i16,
}
pub enum PlatformProxy {
    Mac(Mac),
    Windows(Windows),
    Linux(Linux),
}
pub enum RedirectMode {
    Proxy,     // 拦截到代理服务器，走你的代理逻辑，记录日志之类
    Direct,    // 直连转发，不经过代理
}
pub trait TProxy {
    fn backup(&self) -> io::Result<()>;
    fn restore(&self) -> io::Result<()>;
    fn write(&self, content: Vec<PortRedirect>) -> io::Result<()>;
    fn load_proxy(&self) -> io::Result<()>;
}

struct Mac {
    pf_anchors_path: String,
    pf_path: String,
    anchor_name: String,
}
struct Windows;
struct Linux;

impl PortRedirect {
    fn to_pf_rule(&self) -> String {
        let r = self;
        format!("rdr pass on lo0 inet proto tcp from any to {} port {} -> {} port {}",
            r.src_ip, r.src_port, r.dst_ip, r.dst_port
        )
    }
}

impl TProxy for Mac {
    fn backup(&self) -> io::Result<()> {
        let content = fs::read(&self.pf_path)?;
        let back_path = format!("{}.bak", self.pf_path);
        fs::write(back_path, &content)?;
        Ok(())
    }

    fn restore(&self) -> io::Result<()> {
        let back_path = format!("{}.bak", self.pf_path);
        let content = fs::read(back_path)?;
        fs::write(&self.pf_path, &content)?;
        Ok(())
    }

    // rdr pass on lo0 inet proto tcp from any to any port 81 -> 127.0.0.1 port 8080
    fn write(&self, rules: Vec<PortRedirect>) -> io::Result<()> {
        let pf_anchor = rules.iter().map(|r|r.to_pf_rule())
            .collect::<Vec<String>>()
            .join("\n");
        fs::write(&self.pf_anchors_path, pf_anchor)?;

        let pf_content = fs::read_to_string(&self.pf_path)?;
        let mut lines = pf_content.lines().map(|s| s.to_string()).collect::<Vec<String>>();
        let pos = lines.iter().rposition(|l| l.trim_start().starts_with("rdr-anchor"));
        match pos {
            Some(pos) => {
                lines.insert(pos + 1, format!("rdr-anchor \"{}\"", self.anchor_name))
            },
            None => {
                lines.push(format!("rdr-anchor \"{}\"", self.anchor_name));
            }
        }

        lines.push(format!("anchor \"{}\"", self.anchor_name));
        lines.push(format!("load anchor \"{}\" from \"{}\"", self.anchor_name, self.pf_anchors_path));
        fs::write(&self.pf_path, lines.join("\n"))?;
        Ok(())
    }

    fn load_proxy(&self) -> io::Result<()> {
        Command::new("sudo")
            .args(["pfctl", "-f", "/etc/pf.conf"])
            .status()?;
        Command::new("sudo")
            .args(["pfctl", "-e"])
            .status()?;
        Ok(())
    }
}

impl TProxy for Windows {
    fn backup(&self) -> io::Result<()> {
        todo!()
    }

    fn restore(&self) -> io::Result<()> {
        todo!()
    }

    fn write(&self, content: Vec<PortRedirect>) -> io::Result<()> {
        todo!()
    }

    fn load_proxy(&self) -> io::Result<()> {
        todo!()
    }

}

impl TProxy for Linux {
    fn backup(&self) -> io::Result<()> {
        todo!()
    }

    fn restore(&self) -> io::Result<()> {
        todo!()
    }

    fn write(&self, content: Vec<PortRedirect>) -> io::Result<()> {
        todo!()
    }

    fn load_proxy(&self) -> io::Result<()> {
        todo!()
    }

}

impl PlatformProxy {
    pub fn backup(&self) -> io::Result<()> {
        match self {
            PlatformProxy::Mac(p) => p.backup(),
            PlatformProxy::Windows(p) => p.backup(),
            PlatformProxy::Linux(p) => p.backup(),
        }
    }

    pub fn restore(&self) -> io::Result<()> {
        match self {
            PlatformProxy::Mac(p) => p.restore(),
            PlatformProxy::Windows(p) => p.restore(),
            PlatformProxy::Linux(p) => p.restore(),
        }
    }

    pub fn write(&self, rules: Vec<PortRedirect>) -> io::Result<()> {
        match self {
            PlatformProxy::Mac(p) => p.write(rules),
            PlatformProxy::Windows(p) => p.write(rules),
            PlatformProxy::Linux(p) => p.write(rules),
        }
    }

    pub fn load_proxy(&self) -> io::Result<()> {
        match self {
            PlatformProxy::Mac(p) => p.load_proxy(),
            PlatformProxy::Windows(p) => p.load_proxy(),
            PlatformProxy::Linux(p) => p.load_proxy(),
        }
    }
}

fn load_platform() -> PlatformProxy {
    #[cfg(target_os = "macos")]
    {
        PlatformProxy::Mac(Mac {
            pf_anchors_path: "/etc/pf.anchors/shadow_proxy".to_string(),
            pf_path: "/etc/pf.conf".to_string(),
            anchor_name: "shadow_proxy".to_string(),
        })
    }
    #[cfg(target_os = "windows")]
    {
        PlatformProxy::Windows(Windows {})
    }
    #[cfg(target_os = "linux")]
    {
        PlatformProxy::Linux(Linux {})
    }
}


pub fn init(rules: Vec<PortRedirect>) -> io::Result<()> {
    let platform = load_platform();
    platform.backup()?;
    platform.write(rules)?;
    platform.load_proxy()
}
fn ask_sudo_gui(command: &str) -> std::io::Result<()> {
    let script = format!(
        "do shell script \"{}\" with administrator privileges",
        command.replace("\"", "\\\"")
    );

    let status = Command::new("osascript")
        .arg("-e")
        .arg(script)
        .status()?;

    if !status.success() {
        eprintln!("User cancelled or command failed");
    }

    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use security_framework::authorization::*;

    #[test]
    fn test_macos() {
        // let auth = Authorization::new(
        //     None, // environment (不用)
        //     None, // rights (None=让系统自动处理)
        //     Flags::DEFAULTS | Flags::INTERACTION_ALLOWED | Flags::PREAUTHORIZE
        // ).unwrap();
        let r1 = PortRedirect {
            mode: RedirectMode::Proxy,
            src_ip: "192.168.0.1".to_string(),
            src_port: 8888,
            dst_ip: "127.0.0.1".to_string(),
            dst_port: 7777,
        };
        let r2 = PortRedirect {
            mode: RedirectMode::Proxy,
            src_ip: "192.168.0.2".to_string(),
            src_port: 8888,
            dst_ip: "127.0.0.1".to_string(),
            dst_port: 7777,
        };
        let vec = vec![r1, r2];
        init(vec).unwrap();
    }
}