//! The read side of snapshots: [`latest_snapshot`], the `last_export` diff mode's
//! baseline lookup, and [`snapshot_for_run`], one run's own snapshot.
//!
//! [`latest_snapshot`] is ordered strictly by `created_at DESC` (ties broken by `id DESC`, the
//! insertion order) — no other filtering. Invariant I6 is enforced entirely on the
//! write side ([`crate::run::record_export_run`]): a cancelled/failed *new* run never
//! creates a `snapshot` row in the first place, so this simple "give me the newest
//! one" query can never surface a corrupted baseline for new data. Imported legacy
//! history rows are a deliberate exception — see `crate::import`'s module docs.

use rusqlite::{Connection, OptionalExtension, params};

use crate::error::Result;
use crate::types::{StoredSnapshot, StoredSnapshotFile};

pub fn latest_snapshot(
    conn: &Connection,
    project_id: i64,
) -> Result<Option<(StoredSnapshot, Vec<StoredSnapshotFile>)>> {
    snapshot_where(
        conn,
        "SELECT id, project_id, run_id, created_at, file_count, bytes_total
         FROM snapshot
         WHERE project_id = ?1
         ORDER BY created_at DESC, id DESC
         LIMIT 1",
        project_id,
    )
}

/// The snapshot one export run recorded. `None` for a run that recorded none (it failed
/// or was cancelled), for one pruned by retention, and for an unknown id.
pub fn snapshot_for_run(
    conn: &Connection,
    run_id: i64,
) -> Result<Option<(StoredSnapshot, Vec<StoredSnapshotFile>)>> {
    snapshot_where(
        conn,
        "SELECT id, project_id, run_id, created_at, file_count, bytes_total
         FROM snapshot
         WHERE run_id = ?1
         ORDER BY id DESC
         LIMIT 1",
        run_id,
    )
}

/// The single snapshot `sql` selects for `key`, with its files in path order.
fn snapshot_where(
    conn: &Connection,
    sql: &str,
    key: i64,
) -> Result<Option<(StoredSnapshot, Vec<StoredSnapshotFile>)>> {
    let snapshot = conn
        .query_row(sql, params![key], |row| {
            Ok(StoredSnapshot {
                id: row.get(0)?,
                project_id: row.get(1)?,
                run_id: row.get(2)?,
                created_at: row.get(3)?,
                file_count: row.get(4)?,
                bytes_total: row.get(5)?,
            })
        })
        .optional()?;

    let Some(snapshot) = snapshot else {
        return Ok(None);
    };

    let mut stmt = conn.prepare(
        "SELECT id, snapshot_id, rel_path, sha256, size_bytes, loc, mtime_ns
         FROM snapshot_file
         WHERE snapshot_id = ?1
         ORDER BY rel_path",
    )?;
    let files = stmt
        .query_map(params![snapshot.id], |row| {
            Ok(StoredSnapshotFile {
                id: row.get(0)?,
                snapshot_id: row.get(1)?,
                rel_path: row.get(2)?,
                sha256: row.get(3)?,
                size_bytes: row.get(4)?,
                loc: row.get(5)?,
                mtime_ns: row.get(6)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(Some((snapshot, files)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migrations::open;
    use crate::project::find_or_create_project;
    use crate::run::record_export_run;
    use crate::types::{NewExportRun, NewSnapshot, NewSnapshotFile};

    fn run(project_id: i64, started_at: i64) -> NewExportRun {
        NewExportRun {
            project_id,
            started_at,
            finished_at: Some(started_at),
            profile: None,
            safe_mode: None,
            diff_mode: None,
            files_copied: None,
            bytes_total: None,
            tokens_est: None,
            redacted_count: None,
            cancelled: false,
            result_path: None,
        }
    }

    #[test]
    fn no_snapshot_yet_returns_none() {
        let dir = tempfile::tempdir().unwrap();
        let conn = open(&dir.path().join("homedeck.db")).unwrap();
        let project_id = find_or_create_project(&conn, "/repo", "Repo", None).unwrap();
        assert!(latest_snapshot(&conn, project_id).unwrap().is_none());
    }

    #[test]
    fn each_run_returns_its_own_snapshot_and_a_failed_run_none() {
        let dir = tempfile::tempdir().unwrap();
        let mut conn = open(&dir.path().join("homedeck.db")).unwrap();
        let project_id = find_or_create_project(&conn, "/repo", "Repo", None).unwrap();
        let file = |name: &str| NewSnapshotFile {
            rel_path: name.to_string(),
            sha256: name.to_string(),
            size_bytes: 1,
            loc: 1,
            mtime_ns: None,
        };
        let mut record = |started_at, files: Option<Vec<NewSnapshotFile>>| {
            let snapshot = NewSnapshot {
                created_at: started_at,
                file_count: 1,
                bytes_total: 1,
            };
            record_export_run(
                &mut conn,
                run(project_id, started_at),
                &[],
                &[],
                &[],
                files.as_deref().map(|files| (snapshot, files)),
            )
            .unwrap()
        };
        let first = record(100, Some(vec![file("b.txt"), file("a.txt")]));
        let failed = record(150, None);
        let second = record(200, Some(vec![file("c.txt")]));

        let names = |run_id| {
            snapshot_for_run(&conn, run_id)
                .unwrap()
                .map(|(snapshot, files)| {
                    assert_eq!(snapshot.run_id, Some(run_id));
                    files.into_iter().map(|f| f.rel_path).collect::<Vec<_>>()
                })
        };
        assert_eq!(names(first).unwrap(), ["a.txt", "b.txt"]);
        assert_eq!(names(second).unwrap(), ["c.txt"]);
        assert_eq!(names(failed), None);
        assert_eq!(names(9999), None);
    }

    #[test]
    fn returns_the_most_recently_created_snapshot() {
        let dir = tempfile::tempdir().unwrap();
        let mut conn = open(&dir.path().join("homedeck.db")).unwrap();
        let project_id = find_or_create_project(&conn, "/repo", "Repo", None).unwrap();

        let older_files = vec![NewSnapshotFile {
            rel_path: "a.txt".to_string(),
            sha256: "old".to_string(),
            size_bytes: 1,
            loc: 1,
            mtime_ns: None,
        }];
        record_export_run(
            &mut conn,
            run(project_id, 100),
            &[],
            &[],
            &[],
            Some((
                NewSnapshot {
                    created_at: 100,
                    file_count: 1,
                    bytes_total: 1,
                },
                &older_files,
            )),
        )
        .unwrap();

        let newer_files = vec![NewSnapshotFile {
            rel_path: "b.txt".to_string(),
            sha256: "new".to_string(),
            size_bytes: 2,
            loc: 2,
            mtime_ns: None,
        }];
        record_export_run(
            &mut conn,
            run(project_id, 200),
            &[],
            &[],
            &[],
            Some((
                NewSnapshot {
                    created_at: 200,
                    file_count: 1,
                    bytes_total: 2,
                },
                &newer_files,
            )),
        )
        .unwrap();

        let (snapshot, files) = latest_snapshot(&conn, project_id).unwrap().unwrap();
        assert_eq!(snapshot.created_at, 200);
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].rel_path, "b.txt");
    }
}
