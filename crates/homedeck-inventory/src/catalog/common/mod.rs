//! Collectors that work the same on every OS because they read files or the
//! `homedeck-*` crates, not the OS's own tools.

mod browsers;
mod dev;
mod env;
mod files;
mod finds;
mod sizes;
mod system;

pub(super) use browsers::{chromium, firefox};
pub(super) use dev::{cpp_toolchain, docker, dotnet, git, go, node, python, rust, vscode};
pub(super) use env::{environment_variables, path_entries};
pub(super) use files::{config_backup, fonts, hosts_file, ssh_keys};
pub(super) use finds::easy_to_lose_data;
pub(super) use sizes::user_folder_sizes;
pub(super) use system::{listening_ports, processes, startup_programs};
