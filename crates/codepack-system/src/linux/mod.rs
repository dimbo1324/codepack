pub(crate) mod mounts;
pub(crate) mod parse;
pub(crate) mod proc_parse;

#[cfg(target_os = "linux")]
mod actions;
#[cfg(target_os = "linux")]
mod host;
#[cfg(target_os = "linux")]
mod live;

#[cfg(target_os = "linux")]
pub(crate) use actions::{Pinned, is_running, pin};
#[cfg(target_os = "linux")]
pub(crate) use host::{host, volumes};
#[cfg(target_os = "linux")]
pub(crate) use live::{processes, sockets};

#[cfg(target_os = "linux")]
pub(crate) fn autostart() -> Result<Vec<crate::autostart::AutostartEntry>, crate::model::SystemError>
{
    use crate::autostart::xdg::{Locations, list};

    let value = |name: &str| std::env::var_os(name);
    list(&Locations::from_environment(
        value("HOME"),
        value("XDG_CONFIG_HOME"),
        value("XDG_CONFIG_DIRS"),
    ))
}
