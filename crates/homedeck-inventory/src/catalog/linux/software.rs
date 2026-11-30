//! Linux installed software, package managers and desktop defaults.

use std::fs;
use std::path::Path;

use crate::ctx::Ctx;
use crate::error::SectionResult;
use crate::exec::CommandSpec;
use crate::sources::UserDirs;

use super::super::unix;

pub(super) fn installed_programs(ctx: &mut Ctx<'_>) -> SectionResult {
    let candidates: [(&str, &[&str]); 4] = [
        (
            "dpkg-query",
            &["-W", "-f=${Package},${Version},${Architecture}\n"],
        ),
        (
            "rpm",
            &["-qa", "--qf", "%{NAME},%{VERSION}-%{RELEASE},%{ARCH}\n"],
        ),
        ("pacman", &["-Q"]),
        ("apk", &["info", "-v"]),
    ];
    for (program, args) in candidates {
        if !ctx.has_tool(program) {
            continue;
        }
        if let Some(list) = ctx.cmd_data(program, args) {
            let count = list.lines().count();
            ctx.line(&format!("{count} packages from {program}"));
            ctx.write_data_file("packages", "installed_packages.csv", &list);
            ctx.line(list.trim_end());
            return Ok(());
        }
    }
    ctx.note("no supported package database was found (dpkg, rpm, pacman, apk)");
    Ok(())
}

pub(super) fn package_managers(ctx: &mut Ctx<'_>) -> SectionResult {
    if ctx.has_tool("apt-mark") {
        if let Some(manual) = ctx.cmd_data("apt-mark", &["showmanual"]) {
            ctx.heading("apt: installed on request");
            ctx.line(&format!("{} packages", manual.lines().count()));
            ctx.write_data_file("packages", "apt-manual.txt", &manual);
            ctx.note("restore with: xargs -a apt-manual.txt sudo apt install");
        }
        ctx.show("apt: held", &CommandSpec::new("apt-mark", &["showhold"]));
        unix::copy_if_present(ctx, "packages", Path::new("/etc/apt/sources.list"));
        for entry in fs::read_dir("/etc/apt/sources.list.d")
            .into_iter()
            .flatten()
            .flatten()
        {
            let name = format!("apt-{}", entry.file_name().to_string_lossy());
            ctx.copy_config("packages", &entry.path(), &name);
        }
    }
    if ctx.has_tool("pacman")
        && let Some(explicit) = ctx.cmd_data("pacman", &["-Qqe"])
    {
        ctx.write_data_file("packages", "pacman-explicit.txt", &explicit);
    }
    if ctx.has_tool("flatpak")
        && let Some(apps) = ctx.cmd_data("flatpak", &["list", "--app", "--columns=application"])
    {
        ctx.write_data_file("packages", "flatpak-apps.txt", &apps);
        ctx.note("restore with: xargs -a flatpak-apps.txt flatpak install");
    }
    if ctx.has_tool("snap") {
        ctx.show("snap", &CommandSpec::new("snap", &["list"]));
    }
    if ctx.has_tool("brew") {
        ctx.show("Homebrew", &CommandSpec::new("brew", &["leaves"]));
    }
    Ok(())
}

pub(super) fn desktop_settings(ctx: &mut Ctx<'_>) -> SectionResult {
    for (label, schema, key) in [
        ("GTK theme", "org.gnome.desktop.interface", "gtk-theme"),
        ("Icon theme", "org.gnome.desktop.interface", "icon-theme"),
        (
            "Colour scheme",
            "org.gnome.desktop.interface",
            "color-scheme",
        ),
        ("Interface font", "org.gnome.desktop.interface", "font-name"),
        ("Wallpaper", "org.gnome.desktop.background", "picture-uri"),
        ("Pinned apps", "org.gnome.shell", "favorite-apps"),
    ] {
        ctx.show(label, &CommandSpec::new("gsettings", &["get", schema, key]));
    }
    if let Some(dump) = ctx.cmd_data("dconf", &["dump", "/"]) {
        if let Some(path) = ctx.backup_path("desktop", "dconf-settings.ini") {
            let _ = fs::write(&path, dump);
            if let Some(directory) = path.parent().map(Path::to_path_buf) {
                ctx.triage_dir(&directory, "desktop");
            }
        }
        ctx.note("restore with: dconf load / < dconf-settings.ini");
    }
    Ok(())
}

pub(super) fn default_apps(ctx: &mut Ctx<'_>) -> SectionResult {
    for mime in [
        "text/html",
        "x-scheme-handler/http",
        "x-scheme-handler/mailto",
        "application/pdf",
        "text/plain",
        "inode/directory",
        "image/png",
        "video/mp4",
    ] {
        ctx.check()?;
        if let Some(app) = ctx.cmd_data("xdg-mime", &["query", "default", mime]) {
            ctx.line(&format!("{mime}: {}", app.trim()));
        }
    }
    if let Some(dirs) = UserDirs::current(ctx.os()) {
        unix::copy_if_present(
            ctx,
            "default_apps",
            &dirs.roaming_data.join("mimeapps.list"),
        );
    }
    Ok(())
}
