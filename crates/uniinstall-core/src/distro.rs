//! Linux distribution detection based on `os-release`.
//!
//! Spec: <https://www.freedesktop.org/software/systemd/man/latest/os-release.html>

use std::fs;
use std::path::Path;

use crate::error::{Error, Result};

const OS_RELEASE_PATHS: &[&str] = &["/etc/os-release", "/usr/lib/os-release"];

/// A family groups distributions sharing the same native package manager.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistroFamily {
    /// pacman (+ AUR)
    Arch,
    /// apt
    Debian,
    /// dnf
    Fedora,
    /// zypper
    Suse,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OsRelease {
    /// Lowercase identifier, e.g. `"ubuntu"`. Defaults to `"linux"` when missing.
    pub id: String,
    /// Parent distributions, closest first, e.g. `["ubuntu", "debian"]`.
    pub id_like: Vec<String>,
    /// Human-readable name. Defaults to `"Linux"` when missing.
    pub pretty_name: String,
    /// `None` on rolling releases.
    pub version_id: Option<String>,
}

fn family_from_id(id: &str) -> Option<DistroFamily> {
    match id {
        "arch" => Some(DistroFamily::Arch),
        "debian" | "ubuntu" => Some(DistroFamily::Debian),
        "fedora" | "rhel" | "centos" => Some(DistroFamily::Fedora),
        "opensuse" | "opensuse-leap" | "opensuse-tumbleweed" | "suse" => Some(DistroFamily::Suse),
        _ => None,
    }
}

impl OsRelease {
    pub fn detect() -> Result<Self> {
        for path in OS_RELEASE_PATHS {
            let path = Path::new(path);
            if path.exists() {
                let content = fs::read_to_string(path).map_err(|source| Error::Io {
                    path: path.to_path_buf(),
                    source,
                })?;
                return Ok(Self::parse(&content));
            }
        }
        Err(Error::OsReleaseNotFound)
    }

    /// Parses `os-release` content: one `KEY=value` per line, values optionally
    /// wrapped in single or double quotes, `ID_LIKE` space-separated.
    /// Blank lines, `#` comments, malformed lines and unknown keys are ignored.
    /// Never panics.
    pub fn parse(content: &str) -> Self {
        let mut os_infos = Self {
            id: "linux".to_string(),
            pretty_name: "Linux".to_string(),
            ..Default::default()
        };

        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let final_value = value
                .strip_prefix('"')
                .and_then(|v| v.strip_suffix('"'))
                .or_else(|| value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
                .unwrap_or(value);
            match key {
                "ID" => os_infos.id = final_value.to_string(),
                "ID_LIKE" => {
                    os_infos.id_like = final_value.split_whitespace().map(String::from).collect()
                }
                "PRETTY_NAME" => os_infos.pretty_name = final_value.to_string(),
                "VERSION_ID" => os_infos.version_id = Some(final_value.to_string()),
                _ => {}
            }
        }
        os_infos
    }

    /// Checks `id` first, then each `id_like` entry in order; first match wins.
    pub fn family(&self) -> DistroFamily {
        family_from_id(&self.id)
            .or_else(|| self.id_like.iter().find_map(|id| family_from_id(id)))
            .unwrap_or(DistroFamily::Unknown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ARCH: &str = r#"NAME="Arch Linux"
PRETTY_NAME="Arch Linux"
ID=arch
BUILD_ID=rolling
ANSI_COLOR="38;2;23;147;209"
HOME_URL="https://archlinux.org/"
"#;

    const ENDEAVOUR: &str = r#"NAME="EndeavourOS"
PRETTY_NAME="EndeavourOS"
ID="endeavouros"
ID_LIKE="arch"
BUILD_ID="2026.04.27"
"#;

    const UBUNTU: &str = r#"PRETTY_NAME="Ubuntu 24.04.1 LTS"
NAME="Ubuntu"
VERSION_ID="24.04"
VERSION="24.04.1 LTS (Noble Numbat)"
ID=ubuntu
ID_LIKE=debian
"#;

    const POP: &str = r#"NAME="Pop!_OS"
VERSION_ID="22.04"
ID=pop
ID_LIKE="ubuntu debian"
PRETTY_NAME="Pop!_OS 22.04 LTS"
"#;

    const FEDORA: &str = r#"NAME="Fedora Linux"
VERSION_ID=41
ID=fedora
PRETTY_NAME="Fedora Linux 41 (Workstation Edition)"
"#;

    const ROCKY: &str = r#"NAME="Rocky Linux"
ID="rocky"
ID_LIKE="rhel centos fedora"
VERSION_ID="9.4"
PRETTY_NAME="Rocky Linux 9.4 (Blue Onyx)"
"#;

    const TUMBLEWEED: &str = r#"NAME="openSUSE Tumbleweed"
ID="opensuse-tumbleweed"
ID_LIKE="opensuse suse"
PRETTY_NAME="openSUSE Tumbleweed"
"#;

    #[test]
    fn parse_unquoted_and_quoted_values() {
        let os = OsRelease::parse(UBUNTU);
        assert_eq!(os.id, "ubuntu");
        assert_eq!(os.id_like, vec!["debian"]);
        assert_eq!(os.pretty_name, "Ubuntu 24.04.1 LTS");
        assert_eq!(os.version_id.as_deref(), Some("24.04"));
    }

    #[test]
    fn parse_id_like_list() {
        let os = OsRelease::parse(POP);
        assert_eq!(os.id, "pop");
        assert_eq!(os.id_like, vec!["ubuntu", "debian"]);
    }

    #[test]
    fn parse_rolling_release_has_no_version() {
        let os = OsRelease::parse(ARCH);
        assert_eq!(os.id, "arch");
        assert!(os.id_like.is_empty());
        assert_eq!(os.version_id, None);
    }

    #[test]
    fn parse_single_quotes() {
        let os = OsRelease::parse("ID='void'\nPRETTY_NAME='Void Linux'\n");
        assert_eq!(os.id, "void");
        assert_eq!(os.pretty_name, "Void Linux");
    }

    #[test]
    fn parse_ignores_comments_blank_and_malformed_lines() {
        let content = "# a comment\n\n   \nno equal sign here\nID=debian\n";
        let os = OsRelease::parse(content);
        assert_eq!(os.id, "debian");
    }

    #[test]
    fn parse_value_containing_equal_sign() {
        let os = OsRelease::parse("ID=arch\nPRETTY_NAME=\"a=b\"\n");
        assert_eq!(os.pretty_name, "a=b");
    }

    #[test]
    fn parse_empty_input_uses_spec_defaults() {
        let os = OsRelease::parse("");
        assert_eq!(os.id, "linux");
        assert_eq!(os.pretty_name, "Linux");
        assert!(os.id_like.is_empty());
        assert_eq!(os.version_id, None);
    }

    #[test]
    fn family_from_own_id() {
        assert_eq!(OsRelease::parse(ARCH).family(), DistroFamily::Arch);
        assert_eq!(OsRelease::parse(UBUNTU).family(), DistroFamily::Debian);
        assert_eq!(OsRelease::parse(FEDORA).family(), DistroFamily::Fedora);
    }

    #[test]
    fn family_from_id_like() {
        assert_eq!(OsRelease::parse(ENDEAVOUR).family(), DistroFamily::Arch);
        assert_eq!(OsRelease::parse(POP).family(), DistroFamily::Debian);
        assert_eq!(OsRelease::parse(ROCKY).family(), DistroFamily::Fedora);
        assert_eq!(OsRelease::parse(TUMBLEWEED).family(), DistroFamily::Suse);
    }

    #[test]
    fn family_unknown() {
        assert_eq!(
            OsRelease::parse("ID=void\n").family(),
            DistroFamily::Unknown
        );
        assert_eq!(OsRelease::parse("").family(), DistroFamily::Unknown);
    }
}
