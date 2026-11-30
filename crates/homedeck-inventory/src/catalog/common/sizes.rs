//! What will have to be moved: how big the user's folders are, via `homedeck-disk`.

use homedeck_core::CancellationToken;
use homedeck_disk::{DiskScanOptions, scan};

use crate::ctx::Ctx;
use crate::error::{SectionError, SectionResult};
use crate::sources::UserDirs;

const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

pub(crate) fn user_folder_sizes(ctx: &mut Ctx<'_>) -> SectionResult {
    let Some(dirs) = UserDirs::current(ctx.os()) else {
        return Err(SectionError::failed(
            "the user's home folder could not be found",
        ));
    };
    ctx.line("Sizes are apparent file sizes; links are not followed. The result folder, if it is under the home folder, is counted too.");
    let mut targets = vec![("Home folder", dirs.home.clone(), 40)];
    for (label, path) in [
        ("Program data (local)", dirs.local_data.clone()),
        ("Program data (roaming)", dirs.roaming_data.clone()),
        ("Caches", dirs.cache.clone()),
    ] {
        if !targets.iter().any(|(_, existing, _)| *existing == path) {
            targets.push((label, path, 15));
        }
    }
    for (label, root, top) in targets {
        ctx.check()?;
        if !root.is_dir() {
            continue;
        }
        let local = CancellationToken::new();
        let outer = ctx.cancel_token().clone();
        let deadline = ctx.deadline();
        let watcher = local.clone();
        let report = scan(
            &root,
            &DiskScanOptions {
                top_children: top,
                top_files: 0,
                top_reclaimable: 0,
            },
            &move |_| {
                if outer.is_cancelled() || std::time::Instant::now() >= deadline {
                    watcher.cancel();
                }
            },
            &local,
        );
        match report {
            Ok(report) => {
                ctx.ok_step();
                ctx.heading(&format!("{label}: {}", root.display()));
                ctx.line(&format!(
                    "total {:.2} GB in {} files",
                    report.total_bytes as f64 / GIB,
                    report.total_files
                ));
                for child in report.children {
                    ctx.line(&format!(
                        "{:>9.2} GB  {}",
                        child.bytes as f64 / GIB,
                        child.path
                    ));
                }
            }
            Err(homedeck_disk::DiskError::Cancelled) => {
                ctx.check()?;
                return Err(SectionError::TimedOut);
            }
            Err(error) => ctx.fail_step(&format!("{}: {error}", root.display())),
        }
    }
    Ok(())
}
