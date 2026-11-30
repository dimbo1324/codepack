//! Where on this machine the data worth keeping lives, per OS. One place, because the
//! collectors read these folders and the destination check must keep the result folder
//! out of them.

use std::path::PathBuf;

use crate::os::Os;

/// The folders an OS keeps a user's programs' data in.
#[derive(Debug, Clone)]
pub(crate) struct UserDirs {
    pub os: Os,
    pub home: PathBuf,
    /// `%LOCALAPPDATA%`, `~/Library/Application Support` or `~/.local/share`.
    pub local_data: PathBuf,
    /// `%APPDATA%`, `~/Library/Application Support` or `~/.config`.
    pub roaming_data: PathBuf,
    /// `~/Library/Caches` or `~/.cache`; on Windows the local data folder again.
    pub cache: PathBuf,
}

impl UserDirs {
    pub(crate) fn current(os: Os) -> Option<Self> {
        let home = home_from_env(os)?;
        Some(Self::under(os, home, |name| {
            std::env::var_os(name).map(PathBuf::from)
        }))
    }

    /// `lookup` stands for the environment, so a test can name a different one.
    pub(crate) fn under(os: Os, home: PathBuf, lookup: impl Fn(&str) -> Option<PathBuf>) -> Self {
        match os {
            Os::Windows => {
                let local =
                    lookup("LOCALAPPDATA").unwrap_or_else(|| home.join("AppData").join("Local"));
                let roaming =
                    lookup("APPDATA").unwrap_or_else(|| home.join("AppData").join("Roaming"));
                Self {
                    os,
                    cache: local.clone(),
                    local_data: local,
                    roaming_data: roaming,
                    home,
                }
            }
            Os::Macos => {
                let support = home.join("Library").join("Application Support");
                Self {
                    os,
                    cache: home.join("Library").join("Caches"),
                    local_data: support.clone(),
                    roaming_data: support,
                    home,
                }
            }
            Os::Linux => Self {
                os,
                cache: lookup("XDG_CACHE_HOME").unwrap_or_else(|| home.join(".cache")),
                local_data: lookup("XDG_DATA_HOME")
                    .unwrap_or_else(|| home.join(".local").join("share")),
                roaming_data: lookup("XDG_CONFIG_HOME").unwrap_or_else(|| home.join(".config")),
                home,
            },
        }
    }

    pub(crate) fn ssh_dir(&self) -> PathBuf {
        self.home.join(".ssh")
    }

    /// `(name, user-data folder)` of each Chromium-family browser that is installed.
    pub(crate) fn chromium_browsers(&self) -> Vec<(&'static str, PathBuf)> {
        let l = &self.local_data;
        let r = &self.roaming_data;
        let candidates: Vec<(&'static str, PathBuf)> = match self.os {
            Os::Windows => vec![
                ("Chrome", l.join("Google").join("Chrome").join("User Data")),
                ("Edge", l.join("Microsoft").join("Edge").join("User Data")),
                (
                    "Brave",
                    l.join("BraveSoftware")
                        .join("Brave-Browser")
                        .join("User Data"),
                ),
                (
                    "Yandex",
                    l.join("Yandex").join("YandexBrowser").join("User Data"),
                ),
                ("Vivaldi", l.join("Vivaldi").join("User Data")),
                ("Opera", r.join("Opera Software").join("Opera Stable")),
            ],
            Os::Macos => vec![
                ("Chrome", l.join("Google").join("Chrome")),
                ("Edge", l.join("Microsoft Edge")),
                ("Brave", l.join("BraveSoftware").join("Brave-Browser")),
                ("Vivaldi", l.join("Vivaldi")),
                ("Chromium", l.join("Chromium")),
                ("Opera", l.join("com.operasoftware.Opera")),
            ],
            Os::Linux => vec![
                ("Chrome", r.join("google-chrome")),
                ("Edge", r.join("microsoft-edge")),
                ("Brave", r.join("BraveSoftware").join("Brave-Browser")),
                ("Vivaldi", r.join("vivaldi")),
                ("Chromium", r.join("chromium")),
                ("Opera", r.join("opera")),
                (
                    "Chrome (Flatpak)",
                    self.home
                        .join(".var/app/com.google.Chrome/config/google-chrome"),
                ),
            ],
        };
        candidates
            .into_iter()
            .filter(|(_, directory)| directory.is_dir())
            .collect()
    }

    /// The folder holding Firefox's `profiles.ini` and `Profiles`.
    pub(crate) fn firefox_root(&self) -> PathBuf {
        match self.os {
            Os::Windows => self.roaming_data.join("Mozilla").join("Firefox"),
            Os::Macos => self.local_data.join("Firefox"),
            Os::Linux => {
                let classic = self.home.join(".mozilla").join("firefox");
                let snap = self.home.join("snap/firefox/common/.mozilla/firefox");
                if classic.is_dir() || !snap.is_dir() {
                    classic
                } else {
                    snap
                }
            }
        }
    }

    /// Folders the destination must stay out of: the result folder is never written
    /// into a place this run reads from.
    pub(crate) fn protected(&self) -> Vec<PathBuf> {
        let mut roots = vec![self.ssh_dir(), self.firefox_root()];
        roots.extend(self.chromium_browsers().into_iter().map(|(_, dir)| dir));
        // The program-data roots as a whole are not protected: the temporary folder lives
        // under them on Windows, and only the places whose files are copied matter.
        roots.push(self.roaming_data.join("Code").join("User"));
        roots.push(self.local_data.join("Code").join("User"));
        match self.os {
            Os::Windows => {
                roots.push(
                    self.local_data
                        .join("Microsoft")
                        .join("Windows")
                        .join("Fonts"),
                );
                roots.push(
                    self.local_data
                        .join("Microsoft")
                        .join("Windows")
                        .join("Themes"),
                );
            }
            Os::Macos => {
                roots.push(self.home.join("Library").join("Fonts"));
                roots.push(self.home.join("Library").join("LaunchAgents"));
            }
            Os::Linux => {
                roots.push(self.local_data.join("fonts"));
                roots.push(self.home.join(".fonts"));
            }
        }
        roots.retain(|root| root.exists());
        roots
    }
}

fn home_from_env(os: Os) -> Option<PathBuf> {
    let primary = if os == Os::Windows {
        "USERPROFILE"
    } else {
        "HOME"
    };
    std::env::var_os(primary)
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_linux_home_without_xdg_variables_uses_the_conventional_folders() {
        let dirs = UserDirs::under(Os::Linux, PathBuf::from("/home/a"), |_| None);
        assert_eq!(dirs.roaming_data, PathBuf::from("/home/a/.config"));
        assert_eq!(dirs.local_data, PathBuf::from("/home/a/.local/share"));
        assert_eq!(dirs.cache, PathBuf::from("/home/a/.cache"));
    }

    #[test]
    fn xdg_variables_win_on_linux() {
        let dirs = UserDirs::under(Os::Linux, PathBuf::from("/home/a"), |name| {
            (name == "XDG_CONFIG_HOME").then(|| PathBuf::from("/cfg"))
        });
        assert_eq!(dirs.roaming_data, PathBuf::from("/cfg"));
    }

    #[test]
    fn windows_folders_come_from_the_environment_when_it_says_so() {
        let dirs = UserDirs::under(Os::Windows, PathBuf::from("C:/Users/a"), |name| {
            (name == "LOCALAPPDATA").then(|| PathBuf::from("D:/Local"))
        });
        assert_eq!(dirs.local_data, PathBuf::from("D:/Local"));
        assert_eq!(
            dirs.roaming_data,
            PathBuf::from("C:/Users/a").join("AppData").join("Roaming")
        );
    }
}
