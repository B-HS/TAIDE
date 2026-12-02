use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};

use taide_infra::clock::{now_epoch_ms, MS_PER_SECOND};
use taide_infra::language::{self, LanguageOverlay};
use taide_infra::persist;
use taide_infra::trash::Trash;
use taide_model::error::{AppError, AppErrorKind, AppResult};
use taide_model::file::{
    EditorConfigOptions, FileSizeTier, OpenedFile, LARGE_FILE_BYTES, LARGE_FILE_LINES, READ_ONLY_FILE_BYTES, REFUSED_FILE_BYTES,
};
use taide_model::ids::{MirrorWriteId, ProjectId, TabId};
use taide_model::paths::AppPaths;

use super::editorconfig;

const BINARY_SNIFF_BYTES: usize = 8_000;
const MIRROR_FILE_SUFFIX: &str = ".json";
const FNV_OFFSET_BASIS: u64 = 0xcbf29ce484222325;
const FNV_PRIME: u64 = 0x100000001b3;
const UNTITLED_MIRROR_DIR_NAME: &str = "untitled";
static MIRROR_MUTATION_LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct MirrorFile {
    path: String,
    content: String,
    saved_at_ms: f64,
    #[serde(default)]
    disk_modified_ms: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    write_id: Option<MirrorWriteId>,
}

pub use taide_model::file::{MirrorEntry, MirrorWriteReceipt, UntitledMirrorEntry};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct UntitledMirrorFile {
    tab_id: String,
    content: String,
    saved_at_ms: f64,
}

/// Translates [`open_file`]'s `metadata` failure. Only `NotFound` is rewritten — into the same
/// `error.file.notFound` the layout domain raises when it pre-validates a file tab — because that
/// is the one failure the user routinely provokes (opening a path from a stale index, or a file
/// deleted outside the app) and `From<io::Error>`'s untranslated `No such file or directory (os
/// error 2)` used to reach the editor body verbatim, in English, in every locale. Every other io
/// error keeps that blanket conversion: they are environmental (permissions, I/O faults) and their
/// os-level text is the only diagnostic detail there is.
fn open_metadata_error(path: &Path, error: std::io::Error) -> AppError {
    if error.kind() != std::io::ErrorKind::NotFound {
        return AppError::from(error);
    }

    AppError::localized(
        AppErrorKind::NotFound,
        "error.file.notFound",
        format!("file not found: {}", path.display()),
    )
    .with_arg("path", path.display())
}

/// `editor_config_enabled` is the user's `Settings::editor_config_enabled` toggle, threaded in
/// rather than read here so this stays a pure filesystem function. When it is off (the default) the
/// `.editorconfig` chain is not walked at all, so a project that has no use for it pays nothing per
/// open. A [`FileSizeTier::Refused`] file never carries the properties either — it has no editable
/// buffer for them to apply to.
pub fn open_file(path: &Path, language_overlays: &[LanguageOverlay], editor_config_enabled: bool) -> AppResult<OpenedFile> {
    let metadata = std::fs::metadata(path).map_err(|error| open_metadata_error(path, error))?;
    if !metadata.is_file() {
        return Err(AppError::localized(
            AppErrorKind::InvalidArgument,
            "error.file.notAFile",
            format!("not a file: {}", path.display()),
        )
        .with_arg("path", path.display()));
    }

    let byte_size = metadata.len();
    let modified_ms = modified_epoch_ms(&metadata)?;
    let language_id = language::language_id_for_path(path, language_overlays);
    let path_string = path.to_string_lossy().to_string();

    if byte_size >= REFUSED_FILE_BYTES {
        return Ok(refused_file(path_string, language_id, byte_size, modified_ms));
    }

    let Some(bytes) = read_text_bytes(path, byte_size)? else {
        return Ok(refused_file(path_string, language_id, byte_size, modified_ms));
    };

    let (content, encoding_lossy) = decode_utf8_lossy(bytes);
    let line_count = content.lines().count();

    let tier = if byte_size >= READ_ONLY_FILE_BYTES {
        FileSizeTier::ReadOnly
    } else if byte_size >= LARGE_FILE_BYTES || line_count >= LARGE_FILE_LINES {
        FileSizeTier::Large
    } else {
        FileSizeTier::Normal
    };

    Ok(OpenedFile {
        path: path_string,
        content,
        language_id,
        byte_size: saturate_u32(byte_size),
        line_count: saturate_u32(line_count as u64),
        tier,
        read_only: tier == FileSizeTier::ReadOnly || encoding_lossy,
        encoding_lossy,
        modified_ms,
        editor_config: if editor_config_enabled {
            editorconfig::resolve_for_file(path)
        } else {
            EditorConfigOptions::default()
        },
    })
}

/// Decodes file bytes as UTF-8, reporting whether anything was **lost** doing so — every byte
/// sequence that is not valid UTF-8 becomes U+FFFD and can never be turned back into the original
/// bytes. A file opened this way (EUC-KR, Latin-1, UTF-16 without a NUL in its first
/// [`BINARY_SNIFF_BYTES`], …) must therefore never be written back: `file_save` only carries a
/// `String`, so saving would replace the undecodable bytes with the replacement character
/// permanently. The `true` flag rides out on [`OpenedFile::encoding_lossy`] and forces
/// `read_only`, which is what actually blocks the save (the editor never produces a draft for a
/// read-only file). Round-tripping such a file — decoding with its real encoding and re-encoding on
/// save — is deliberately out of scope here (`docs/quality-assurance/2026-08-29-full-audit.md`
/// §4-A-3, backlog §7); the point of this function is only that the loss stops being *silent*.
///
/// The lossless path costs nothing extra: `String::from_utf8` validates the `Vec` in place and
/// hands back the same allocation, and only the already-broken path pays for the lossy re-decode.
fn decode_utf8_lossy(bytes: Vec<u8>) -> (String, bool) {
    match String::from_utf8(bytes) {
        Ok(text) => (text, false),
        Err(error) => (String::from_utf8_lossy(error.as_bytes()).into_owned(), true),
    }
}

pub fn create_entry(path: &Path, is_dir: bool) -> AppResult<()> {
    if path.exists() {
        return Err(AppError::InvalidArgument(format!("already exists: {}", path.display())));
    }

    if is_dir {
        return Ok(std::fs::create_dir_all(path)?);
    }

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::OpenOptions::new().write(true).create_new(true).open(path)?;
    Ok(())
}

/// Renames `from` to `to`, refusing to clobber whatever already sits at `to`.
///
/// The single exception is a **case-only rename** — `to` resolving to `from` itself on a
/// case-insensitive filesystem. That is not a destination collision but the one filesystem
/// operation that cannot be expressed as a plain `rename` there: the kernel sees source and target
/// as the same entry and no-ops. It goes through a uniquely-named temporary sibling instead, whose
/// shape `persist::is_temp_sibling` already teaches the watcher to drop from `FsChange` groups, so
/// the two halves surface to the frontend as the single rename the user asked for. A failure
/// between the two halves puts the entry back under its original name rather than leaving it parked
/// at the temporary one.
pub fn rename_entry(from: &Path, to: &Path) -> AppResult<()> {
    if from == to {
        return Ok(());
    }

    if to.symlink_metadata().is_ok() {
        if !is_same_entry(from, to) {
            return Err(destination_exists_error(to));
        }
        return rename_through_temp_sibling(from, to);
    }

    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent)?;
    }
    Ok(std::fs::rename(from, to)?)
}

/// [`Trash`] backed by the operating system's trash, the port every app state starts with.
pub struct SystemTrash;

impl Trash for SystemTrash {
    #[cfg(target_os = "macos")]
    fn move_to_trash(&self, paths: &[PathBuf]) -> AppResult<()> {
        use trash::macos::{DeleteMethod, TrashContextExtMacos};
        use trash::TrashContext;

        let mut context = TrashContext::default();
        context.set_delete_method(DeleteMethod::NsFileManager);
        context.delete_all(paths).map_err(trash_failed)
    }

    #[cfg(not(target_os = "macos"))]
    fn move_to_trash(&self, paths: &[PathBuf]) -> AppResult<()> {
        trash::delete_all(paths).map_err(trash_failed)
    }
}

fn trash_failed(error: trash::Error) -> AppError {
    AppError::localized(
        AppErrorKind::Internal,
        "error.file.trashFailed",
        format!("failed to move to trash: {error}"),
    )
    .with_arg("detail", &error)
}

pub fn delete_entry(trash: &dyn Trash, path: &Path) -> AppResult<()> {
    trash.move_to_trash(&[path.to_path_buf()])
}

/// Copies `from` to `to`, refusing an existing destination for the same reason [`rename_entry`]
/// does: `std::fs::copy` overwrites a file outright and `copy_dir_recursive` merges into an
/// existing directory, so a paste whose target name collides used to destroy the target's content
/// with no prompt. The frontend's own collision check only ever sees the tree rows it has actually
/// materialized, so a collapsed folder's children are invisible to it — this guard is the one that
/// holds for them (`docs/quality-assurance/2026-08-29-full-audit.md` §4-A-2 · §4-B A2). Unlike
/// [`rename_entry`] there is no same-entry exception: on a case-insensitive filesystem a
/// case-variant destination *is* the source, which the copy-into-self guard below already rejects.
pub fn copy_entry(from: &Path, to: &Path) -> AppResult<()> {
    let metadata = std::fs::metadata(from)?;
    if to == from || to.starts_with(from) {
        return Err(AppError::localized(
            AppErrorKind::InvalidArgument,
            "error.file.copyIntoSelf",
            format!("cannot copy into itself or a subpath: {}", to.display()),
        )
        .with_arg("target", to.display()));
    }
    if to.symlink_metadata().is_ok() {
        return Err(destination_exists_error(to));
    }
    if metadata.is_dir() {
        copy_dir_recursive(from, to)
    } else {
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(from, to)?;
        Ok(())
    }
}

/// `storage_path` (canonicalized by the caller's `ensure_within_root`) only
/// decides *where* the mirror JSON lives on disk — it must be `display_path`,
/// not `storage_path`, that gets written into the stored `MirrorFile.path`.
/// Restoration (`editor-pane.tsx`'s `entry.path === path`) and pruning
/// (`prune_mirrors`'s `keep_paths` from open tabs) both compare against the
/// tab's original, non-canonicalized path string; storing the resolved path
/// instead would silently desync a symlinked file's mirror from its tab,
/// making it invisible to both restore-matching and prune's keep-list.
///
/// The `disk_modified_ms` baseline is read live, right here, from
/// `storage_path`'s own metadata — never accepted as a caller-supplied value.
/// A caller-supplied baseline (the previous design) could only ever be as
/// fresh as whatever the *frontend* last observed the disk to be, which is
/// stale by construction across any render/effect boundary between "the
/// frontend last learned the file's `modifiedMs`" and "this call actually
/// reaches the backend" — including, concretely, a save's own `onSuccess`
/// landing (and refetching a *newer* `modifiedMs`) while an older-scheduled
/// mirror write from before that save is still in flight. Deriving it here
/// instead ties the baseline to the one instant that actually matters: what
/// the disk looked like at the moment this exact write happened, which is
/// the only baseline `list_mirrors`'s `conflict` check can ever legitimately
/// compare an *external* change against. Returned to the caller so
/// `editor-pane.tsx`'s optimistic `FILE.MIRRORS` cache update can reuse the
/// same authoritative value instead of guessing.
pub fn mirror_dirty(
    paths: &AppPaths,
    project_id: &ProjectId,
    storage_path: &Path,
    display_path: &str,
    content: &str,
) -> AppResult<Option<f64>> {
    Ok(mirror_dirty_with_receipt(paths, project_id, storage_path, display_path, content)?
        .entry
        .disk_modified_ms)
}

pub fn mirror_dirty_with_receipt(
    paths: &AppPaths,
    project_id: &ProjectId,
    storage_path: &Path,
    display_path: &str,
    content: &str,
) -> AppResult<MirrorWriteReceipt> {
    let _guard = mirror_mutation_guard()?;
    let disk_modified_ms = current_modified_ms(storage_path);
    let write_id = MirrorWriteId::new();
    let mirror = MirrorFile {
        path: display_path.to_string(),
        content: content.to_string(),
        saved_at_ms: now_epoch_ms(),
        disk_modified_ms,
        write_id: Some(write_id.clone()),
    };
    persist::write_json(&mirror_file_path(paths, project_id, storage_path), &mirror)?;
    Ok(MirrorWriteReceipt {
        write_id,
        entry: MirrorEntry {
            path: mirror.path,
            content: mirror.content,
            saved_at_ms: mirror.saved_at_ms,
            disk_modified_ms,
            conflict: false,
            source_missing: disk_modified_ms.is_none(),
        },
    })
}

pub fn clear_mirror(paths: &AppPaths, project_id: &ProjectId, path: &Path) -> AppResult<()> {
    let _guard = mirror_mutation_guard()?;
    clear_mirror_file(&mirror_file_path(paths, project_id, path))
}

pub fn clear_mirror_if_current(paths: &AppPaths, project_id: &ProjectId, path: &Path, expected: Option<&MirrorEntry>) -> AppResult<bool> {
    let _guard = mirror_mutation_guard()?;
    let target = mirror_file_path(paths, project_id, path);
    let current = persist::read_json::<MirrorFile>(&target)?.map(resolve_mirror);
    if current.as_ref() != expected {
        return Ok(false);
    }
    clear_mirror_file(&target)?;
    Ok(true)
}

pub fn clear_mirror_if_receipt(paths: &AppPaths, project_id: &ProjectId, path: &Path, expected: &MirrorWriteReceipt) -> AppResult<bool> {
    let _guard = mirror_mutation_guard()?;
    let target = mirror_file_path(paths, project_id, path);
    let Some(current) = persist::read_json::<MirrorFile>(&target)? else {
        return Ok(true);
    };
    let expected = MirrorFile {
        path: expected.entry.path.clone(),
        content: expected.entry.content.clone(),
        saved_at_ms: expected.entry.saved_at_ms,
        disk_modified_ms: expected.entry.disk_modified_ms,
        write_id: Some(expected.write_id.clone()),
    };
    if current != expected {
        return Ok(false);
    }
    clear_mirror_file(&target)?;
    Ok(true)
}

fn mirror_mutation_guard() -> AppResult<MutexGuard<'static, ()>> {
    MIRROR_MUTATION_LOCK
        .lock()
        .map_err(|_| AppError::Internal("file mirror mutation lock is poisoned".into()))
}

fn clear_mirror_file(path: &Path) -> AppResult<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

pub fn has_mirror(paths: &AppPaths, project_id: &ProjectId, path: &Path) -> AppResult<bool> {
    Ok(mirror_file_path(paths, project_id, path).try_exists()?)
}

/// Lists restorable mirrors, including those whose source file no longer
/// exists on disk — flagged with [`MirrorEntry::source_missing`].
///
/// Skipping them (the previous behaviour) made the draft unreachable rather
/// than tidy: this listing is the *only* path by which a mirror reaches the
/// frontend, so an external `rm` between two runs silently took the unsaved
/// work with it — hot-exit's whole promise — while the file itself sat intact
/// in `buffers/`. `useRenameEntry` already had to work around exactly this by
/// force-refetching before the old path disappeared; an external delete had no
/// such workaround. Surfacing the mirror with a flag lets the editor offer
/// "원본이 삭제됨 — 다른 이름으로 저장" instead of a plain open error, and
/// `prune_mirrors` still reaps it once its tab is really gone.
fn is_mirror_entry(entry: &std::fs::DirEntry) -> AppResult<bool> {
    Ok(entry.file_type()?.is_file() && !persist::is_temp_sibling(&entry.path()))
}

pub fn list_mirrors(paths: &AppPaths, project_id: &ProjectId) -> AppResult<Vec<MirrorEntry>> {
    let dir = paths.buffers_dir(project_id);
    let entries = match std::fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };

    let mut mirrors = Vec::new();
    for entry in entries {
        let entry = entry?;
        if !is_mirror_entry(&entry)? {
            continue;
        }
        let Some(mirror) = persist::read_json::<MirrorFile>(&entry.path())? else {
            continue;
        };
        mirrors.push(resolve_mirror(mirror));
    }
    Ok(mirrors)
}

fn resolve_mirror(mirror: MirrorFile) -> MirrorEntry {
    let current_disk_modified_ms = current_modified_ms(Path::new(&mirror.path));
    let conflict = match (current_disk_modified_ms, mirror.disk_modified_ms) {
        (Some(current), Some(baseline)) => current > baseline,
        _ => false,
    };
    MirrorEntry {
        path: mirror.path,
        content: mirror.content,
        saved_at_ms: mirror.saved_at_ms,
        disk_modified_ms: current_disk_modified_ms.and(mirror.disk_modified_ms),
        conflict,
        source_missing: current_disk_modified_ms.is_none(),
    }
}

/// Deletes every path-mirror not present in `keep_paths` (currently open
/// tabs). Corrupt/unreadable mirror files are also swept, since they can
/// never be restored anyway.
///
/// Whether the mirrored file still exists on disk is deliberately not part of
/// the decision: a tab whose file was deleted outside the app keeps its draft
/// exactly as long as the tab is open, which is what makes
/// [`MirrorEntry::source_missing`]'s "save as" recovery reachable.
pub fn prune_mirrors(paths: &AppPaths, project_id: &ProjectId, keep_paths: &[String]) -> AppResult<()> {
    let _guard = mirror_mutation_guard()?;
    let dir = paths.buffers_dir(project_id);
    let entries = match std::fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.into()),
    };

    let keep: std::collections::HashSet<&str> = keep_paths.iter().map(String::as_str).collect();
    for entry in entries {
        let entry = entry?;
        if !is_mirror_entry(&entry)? {
            continue;
        }
        let should_remove = match persist::read_json::<MirrorFile>(&entry.path())? {
            Some(mirror) => !keep.contains(mirror.path.as_str()),
            None => true,
        };
        if should_remove {
            std::fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

pub fn mirror_untitled(paths: &AppPaths, project_id: &ProjectId, tab_id: &TabId, content: &str) -> AppResult<()> {
    let mirror = UntitledMirrorFile {
        tab_id: tab_id.as_str().to_string(),
        content: content.to_string(),
        saved_at_ms: now_epoch_ms(),
    };
    persist::write_json(&untitled_mirror_file_path(paths, project_id, tab_id), &mirror)
}

pub fn clear_untitled_mirror(paths: &AppPaths, project_id: &ProjectId, tab_id: &TabId) -> AppResult<()> {
    match std::fs::remove_file(untitled_mirror_file_path(paths, project_id, tab_id)) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

/// Deletes every untitled-tab mirror not present in `keep_tab_ids`. Untitled
/// tabs are no longer volatile (`layout::service::is_volatile` no longer
/// strips them), so a restored layout's tab ids — active tree plus the
/// closed-tab reopen stack — are the authoritative keep set. This complements
/// `prune_mirrors`, which only walks path-mirrors and explicitly skips the
/// `untitled/` subdirectory; without an equivalent sweep here, an untitled
/// tab closed after a restart is never reaped, because the frontend's
/// same-session `pruneUntitledContents` only diffs against its in-memory
/// registry (empty on a fresh boot) rather than the mirrors Rust actually
/// wrote to disk.
pub fn prune_untitled_mirrors(paths: &AppPaths, project_id: &ProjectId, keep_tab_ids: &[TabId]) -> AppResult<()> {
    let dir = untitled_mirror_dir(paths, project_id);
    let entries = match std::fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.into()),
    };

    let keep: std::collections::HashSet<&str> = keep_tab_ids.iter().map(TabId::as_str).collect();
    for entry in entries {
        let entry = entry?;
        if !is_mirror_entry(&entry)? {
            continue;
        }
        let should_remove = match persist::read_json::<UntitledMirrorFile>(&entry.path())? {
            Some(mirror) => !keep.contains(mirror.tab_id.as_str()),
            None => true,
        };
        if should_remove {
            std::fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

pub fn list_untitled_mirrors(paths: &AppPaths, project_id: &ProjectId) -> AppResult<Vec<UntitledMirrorEntry>> {
    let dir = untitled_mirror_dir(paths, project_id);
    let entries = match std::fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };

    let mut mirrors = Vec::new();
    for entry in entries {
        let entry = entry?;
        if !is_mirror_entry(&entry)? {
            continue;
        }
        if let Some(mirror) = persist::read_json::<UntitledMirrorFile>(&entry.path())? {
            mirrors.push(UntitledMirrorEntry {
                tab_id: TabId::from(mirror.tab_id),
                content: mirror.content,
                saved_at_ms: mirror.saved_at_ms,
            });
        }
    }
    Ok(mirrors)
}

#[cfg(unix)]
fn is_same_entry(left: &Path, right: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;

    match (std::fs::symlink_metadata(left), std::fs::symlink_metadata(right)) {
        (Ok(left), Ok(right)) => left.dev() == right.dev() && left.ino() == right.ino(),
        _ => false,
    }
}

#[cfg(not(unix))]
fn is_same_entry(left: &Path, right: &Path) -> bool {
    if left.symlink_metadata().is_ok_and(|metadata| metadata.is_symlink())
        || right.symlink_metadata().is_ok_and(|metadata| metadata.is_symlink())
    {
        return false;
    }
    match (std::fs::canonicalize(left), std::fs::canonicalize(right)) {
        (Ok(left), Ok(right)) => left == right,
        _ => false,
    }
}

fn rename_through_temp_sibling(from: &Path, to: &Path) -> AppResult<()> {
    let temp_path = persist::temp_sibling(to);
    std::fs::rename(from, &temp_path)?;
    if let Err(error) = std::fs::rename(&temp_path, to) {
        std::fs::rename(&temp_path, from).ok();
        return Err(error.into());
    }
    Ok(())
}

fn destination_exists_error(to: &Path) -> AppError {
    AppError::localized(
        AppErrorKind::InvalidArgument,
        "error.file.destinationExists",
        format!("destination already exists: {}", to.display()),
    )
    .with_arg("path", to.display())
}

fn copy_dir_recursive(from: &Path, to: &Path) -> AppResult<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir_recursive(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

fn mirror_file_path(paths: &AppPaths, project_id: &ProjectId, path: &Path) -> PathBuf {
    paths
        .buffers_dir(project_id)
        .join(format!("{}{MIRROR_FILE_SUFFIX}", hash_path(&path.to_string_lossy())))
}

/// Untitled tabs have no filesystem path, so they mirror under a dedicated
/// subdirectory keyed by `TabId` instead of a path hash.
fn untitled_mirror_dir(paths: &AppPaths, project_id: &ProjectId) -> PathBuf {
    paths.buffers_dir(project_id).join(UNTITLED_MIRROR_DIR_NAME)
}

fn untitled_mirror_file_path(paths: &AppPaths, project_id: &ProjectId, tab_id: &TabId) -> PathBuf {
    untitled_mirror_dir(paths, project_id).join(format!("{}{MIRROR_FILE_SUFFIX}", tab_id.as_str()))
}

fn current_modified_ms(path: &Path) -> Option<f64> {
    let metadata = std::fs::metadata(path).ok()?;
    modified_epoch_ms(&metadata).ok()
}

fn hash_path(path: &str) -> String {
    let mut hash = FNV_OFFSET_BASIS;
    for byte in path.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    format!("{hash:016x}")
}

/// Reads a file for the editor buffer, or `None` when its first [`BINARY_SNIFF_BYTES`] contain a
/// NUL — the caller turns that into a [`FileSizeTier::Refused`] response.
///
/// One `open`, one forward pass. [`open_file`] used to sniff through a `File::open` of its own and
/// then hand the path to `std::fs::read`, which opened the file a second time and re-read the bytes
/// the sniff had just looked at (research 3b §2-G); here the sniff window is simply the first chunk
/// of the same reader that goes on to read the rest. This is the shape
/// `search::service::read_scannable_bytes` already uses — including reading the window with
/// `take(..).read_to_end`, which fills the full 8000-byte window where a bare `read` could return a
/// short chunk and sniff less than it meant to.
///
/// Sizing the buffer from `byte_size` preserves the single allocation `std::fs::read` used to get
/// from its own `metadata` call; the only call site has already established that `byte_size` is
/// below `REFUSED_FILE_BYTES`, and a file that grew since that check just makes `read_to_end` grow
/// the buffer as it always would.
fn read_text_bytes(path: &Path, byte_size: u64) -> AppResult<Option<Vec<u8>>> {
    let mut reader = std::fs::File::open(path)?;
    let mut bytes = Vec::with_capacity(usize::try_from(byte_size).unwrap_or(BINARY_SNIFF_BYTES));

    (&mut reader).take(BINARY_SNIFF_BYTES as u64).read_to_end(&mut bytes)?;
    if is_binary(&bytes) {
        return Ok(None);
    }

    reader.read_to_end(&mut bytes)?;
    Ok(Some(bytes))
}

fn is_binary(sniff: &[u8]) -> bool {
    sniff.contains(&0)
}

fn refused_file(path: String, language_id: String, byte_size: u64, modified_ms: f64) -> OpenedFile {
    OpenedFile {
        path,
        content: String::new(),
        language_id,
        byte_size: saturate_u32(byte_size),
        line_count: 0,
        tier: FileSizeTier::Refused,
        read_only: true,
        encoding_lossy: false,
        modified_ms,
        editor_config: EditorConfigOptions::default(),
    }
}

fn saturate_u32(value: u64) -> u32 {
    value.min(u64::from(u32::MAX)) as u32
}

fn modified_epoch_ms(metadata: &std::fs::Metadata) -> AppResult<f64> {
    let modified = metadata.modified().map_err(|error| {
        AppError::localized(
            AppErrorKind::Internal,
            "error.file.mtimeReadFailed",
            format!("failed to read mtime: {error}"),
        )
        .with_arg("detail", &error)
    })?;
    let duration = modified.duration_since(UNIX_EPOCH).map_err(|error| {
        AppError::localized(
            AppErrorKind::Internal,
            "error.file.mtimeConvertFailed",
            format!("failed to convert mtime: {error}"),
        )
        .with_arg("detail", &error)
    })?;
    Ok(duration.as_secs_f64() * MS_PER_SECOND)
}

pub fn read_raw(path: &Path) -> AppResult<Vec<u8>> {
    let metadata = std::fs::metadata(path)?;
    if metadata.len() > READ_ONLY_FILE_BYTES {
        return Err(AppError::localized(
            AppErrorKind::InvalidArgument,
            "error.file.previewTooLarge",
            format!("file is too large to preview: {}", path.display()),
        )
        .with_arg("path", path.display()));
    }
    Ok(std::fs::read(path)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("taide-file-test-{name}-{}", uuid::Uuid::new_v4()))
    }

    fn cleanup(dir: &Path) {
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn mirror_receipt는_동일_내용_시각_디스크_변경과_legacy_쓰기를_구별한다() {
        let dir = temp_dir("mirror-receipt");
        std::fs::create_dir_all(&dir).unwrap();
        let paths = AppPaths::new(dir.clone());
        let project = ProjectId::new();
        let path = dir.join("draft.txt");
        std::fs::write(&path, "disk").unwrap();
        let first = mirror_dirty_with_receipt(&paths, &project, &path, path.to_str().unwrap(), "draft").unwrap();
        let mut second = mirror_dirty_with_receipt(&paths, &project, &path, path.to_str().unwrap(), "draft").unwrap();
        assert_ne!(first.write_id, second.write_id);
        let target = mirror_file_path(&paths, &project, &path);
        {
            let _guard = mirror_mutation_guard().unwrap();
            let mut stored = persist::read_json::<MirrorFile>(&target).unwrap().unwrap();
            stored.saved_at_ms = first.entry.saved_at_ms;
            second.entry.saved_at_ms = first.entry.saved_at_ms;
            persist::write_json(&target, &stored).unwrap();
        }
        assert_eq!(first.entry, second.entry);
        assert!(!clear_mirror_if_receipt(&paths, &project, &path, &first).unwrap());
        std::fs::remove_file(&path).unwrap();
        assert!(list_mirrors(&paths, &project).unwrap()[0].source_missing);
        assert!(clear_mirror_if_receipt(&paths, &project, &path, &second).unwrap());
        assert!(clear_mirror_if_receipt(&paths, &project, &path, &second).unwrap());
        let missing = mirror_dirty_with_receipt(&paths, &project, &path, path.to_str().unwrap(), "missing").unwrap();
        assert!(missing.entry.source_missing);
        assert_eq!(missing.entry.disk_modified_ms, None);
        assert_eq!(
            mirror_dirty(&paths, &project, &path, path.to_str().unwrap(), "missing").unwrap(),
            None
        );
        assert!(!clear_mirror_if_receipt(&paths, &project, &path, &missing).unwrap());
        {
            let _guard = mirror_mutation_guard().unwrap();
            let mut stored = persist::read_json::<MirrorFile>(&target).unwrap().unwrap();
            stored.write_id = None;
            persist::write_json(&target, &stored).unwrap();
            assert_eq!(persist::read_json::<MirrorFile>(&target).unwrap().unwrap().write_id, None);
        }
        assert!(!clear_mirror_if_receipt(&paths, &project, &path, &missing).unwrap());
        assert_eq!(list_mirrors(&paths, &project).unwrap()[0].content, "missing");
        clear_mirror(&paths, &project, &path).unwrap();
        cleanup(&dir);
    }

    #[test]
    fn 조건부_mirror_삭제와_동시_쓰기는_새_초안을_보존한다() {
        const PARTICIPANTS: usize = 2;
        let dir = temp_dir("mirror-conditional-concurrent");
        std::fs::create_dir_all(&dir).unwrap();
        let paths = AppPaths::new(dir.clone());
        let project = ProjectId::new();
        let path = dir.join("draft.txt");
        std::fs::write(&path, "disk").unwrap();
        mirror_dirty(&paths, &project, &path, path.to_str().unwrap(), "old").unwrap();
        let old = list_mirrors(&paths, &project).unwrap().remove(0);
        let barrier = std::sync::Barrier::new(PARTICIPANTS);
        std::thread::scope(|scope| {
            let clear = scope.spawn(|| {
                barrier.wait();
                clear_mirror_if_current(&paths, &project, &path, Some(&old)).unwrap()
            });
            let write = scope.spawn(|| {
                barrier.wait();
                mirror_dirty(&paths, &project, &path, path.to_str().unwrap(), "new").unwrap()
            });
            clear.join().unwrap();
            write.join().unwrap();
        });
        let latest = list_mirrors(&paths, &project).unwrap().remove(0);
        assert_eq!(latest.content, "new");
        assert!(!clear_mirror_if_current(&paths, &project, &path, Some(&old)).unwrap());
        assert!(!clear_mirror_if_current(&paths, &project, &path, None).unwrap());
        std::fs::remove_file(&path).unwrap();
        assert!(!clear_mirror_if_current(&paths, &project, &path, Some(&latest)).unwrap());
        let missing = list_mirrors(&paths, &project).unwrap().remove(0);
        assert!(missing.source_missing);
        assert!(clear_mirror_if_current(&paths, &project, &path, Some(&missing)).unwrap());
        assert!(list_mirrors(&paths, &project).unwrap().is_empty());
        assert!(clear_mirror_if_current(&paths, &project, &path, None).unwrap());
        cleanup(&dir);
    }

    #[test]
    fn 폴더를_자기_하위로_복사하면_거부한다() {
        let dir = temp_dir("copy-self");
        let source = dir.join("src");
        std::fs::create_dir_all(&source).unwrap();
        std::fs::write(source.join("main.rs"), "fn main() {}\n").unwrap();

        assert!(copy_entry(&source, &source.join("src")).is_err());
        assert!(copy_entry(&source, &source).is_err());
        assert!(!source.join("src").exists());

        cleanup(&dir);
    }

    #[test]
    fn 형제_경로로는_폴더를_복사한다() {
        let dir = temp_dir("copy-sibling");
        let source = dir.join("src");
        std::fs::create_dir_all(&source).unwrap();
        std::fs::write(source.join("main.rs"), "fn main() {}\n").unwrap();

        copy_entry(&source, &dir.join("src copy")).expect("copy");

        assert!(dir.join("src copy").join("main.rs").exists());

        cleanup(&dir);
    }

    fn entry_names(dir: &Path) -> Vec<String> {
        std::fs::read_dir(dir)
            .expect("read dir")
            .map(|entry| entry.expect("entry").file_name().to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn 대소문자만_다른_개명은_정규화로_경로가_같아져도_요청한_표기로_반영된다() {
        let dir = temp_dir("rename-case-only");
        std::fs::create_dir_all(&dir).unwrap();
        let lower = dir.join("readme.md");
        let requested = dir.join("README.md");
        std::fs::write(&lower, "hello").unwrap();

        rename_entry(&lower, &requested).expect("rename");

        let names = entry_names(&dir);
        assert!(names.contains(&"README.md".to_string()), "요청한 표기로 개명되어야 한다: {names:?}");
        assert!(
            !names.contains(&"readme.md".to_string()),
            "옛 표기가 남아 있으면 안 된다: {names:?}"
        );
        assert_eq!(names.len(), 1, "임시 이름이 남아 있으면 안 된다: {names:?}");
        assert_eq!(std::fs::read_to_string(&requested).unwrap(), "hello");

        cleanup(&dir);
    }

    #[test]
    fn 개명_목적지에_다른_파일이_있으면_덮어쓰지_않고_거부한다() {
        let dir = temp_dir("rename-destination-exists");
        std::fs::create_dir_all(&dir).unwrap();
        let source = dir.join("a.txt");
        let occupied = dir.join("b.txt");
        std::fs::write(&source, "source").unwrap();
        std::fs::write(&occupied, "must survive").unwrap();

        let error = rename_entry(&source, &occupied).expect_err("목적지가 이미 있으면 실패해야 한다");

        assert_eq!(error.kind(), AppErrorKind::InvalidArgument);
        assert_eq!(std::fs::read_to_string(&occupied).unwrap(), "must survive");
        assert!(source.exists(), "원본은 그대로 남아야 한다");

        cleanup(&dir);
    }

    #[test]
    fn 복사_목적지에_이미_항목이_있으면_거부한다() {
        let dir = temp_dir("copy-destination-exists");
        std::fs::create_dir_all(&dir).unwrap();
        let source = dir.join("a.txt");
        let occupied = dir.join("b.txt");
        std::fs::write(&source, "source").unwrap();
        std::fs::write(&occupied, "must survive").unwrap();

        let error = copy_entry(&source, &occupied).expect_err("목적지가 이미 있으면 실패해야 한다");

        assert_eq!(error.kind(), AppErrorKind::InvalidArgument);
        assert_eq!(std::fs::read_to_string(&occupied).unwrap(), "must survive");

        let source_dir = dir.join("pkg");
        let occupied_dir = dir.join("pkg-copy");
        std::fs::create_dir_all(&source_dir).unwrap();
        std::fs::create_dir_all(&occupied_dir).unwrap();
        std::fs::write(occupied_dir.join("keep.txt"), "keep").unwrap();

        assert!(
            copy_entry(&source_dir, &occupied_dir).is_err(),
            "기존 폴더에 병합하지 않고 거부해야 한다"
        );
        assert_eq!(std::fs::read_to_string(occupied_dir.join("keep.txt")).unwrap(), "keep");

        cleanup(&dir);
    }

    /// EUC-KR bytes for "한글" — no NUL byte, so the binary sniff lets them through to the decoder.
    const EUC_KR_SAMPLE: [u8; 4] = [0xC7, 0xD1, 0xB1, 0xDB];

    #[test]
    fn 비_utf8_파일은_손실_표식과_함께_열람_전용으로_열린다() {
        let dir = temp_dir("lossy-encoding");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("legacy.txt");
        std::fs::write(&file, EUC_KR_SAMPLE).unwrap();

        let opened = open_file(&file, &[], false).expect("open");

        assert!(opened.encoding_lossy, "손실 디코딩은 표식으로 드러나야 한다");
        assert!(opened.read_only, "손실 디코딩된 파일은 저장할 수 없어야 한다");
        assert_eq!(opened.tier, FileSizeTier::Normal, "표식은 크기 티어와 독립이다");
        assert!(opened.content.contains('\u{fffd}'));

        cleanup(&dir);
    }

    #[test]
    fn editorconfig가_꺼져_있으면_체인을_읽지_않는다() {
        let dir = temp_dir("editorconfig-off");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(".editorconfig"), "root = true\n[*]\nindent_size = 2\n").unwrap();
        let file = dir.join("main.rs");
        std::fs::write(&file, "fn main() {}\n").unwrap();

        let opened = open_file(&file, &[], false).expect("open");

        assert_eq!(opened.editor_config, EditorConfigOptions::default());

        cleanup(&dir);
    }

    #[test]
    fn editorconfig가_켜져_있으면_해석_결과가_열기_응답에_실린다() {
        let dir = temp_dir("editorconfig-on");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(".editorconfig"),
            "root = true\n[*]\nindent_style = space\nindent_size = 2\ninsert_final_newline = true\n",
        )
        .unwrap();
        let file = dir.join("main.rs");
        std::fs::write(&file, "fn main() {}\n").unwrap();

        let opened = open_file(&file, &[], true).expect("open");

        assert_eq!(opened.editor_config.indent_size, Some(2));
        assert_eq!(opened.editor_config.insert_final_newline, Some(true));
        assert_eq!(opened.editor_config.trim_trailing_whitespace, None);

        cleanup(&dir);
    }

    #[test]
    fn utf8_파일에는_손실_표식이_붙지_않는다() {
        let dir = temp_dir("lossless-encoding");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("utf8.txt");
        std::fs::write(&file, "한글 hello\n").unwrap();

        let opened = open_file(&file, &[], false).expect("open");

        assert!(!opened.encoding_lossy);
        assert!(!opened.read_only);
        assert_eq!(opened.content, "한글 hello\n");

        cleanup(&dir);
    }

    #[test]
    fn 작은_파일은_normal_티어다() {
        let dir = temp_dir("normal");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("main.rs");
        std::fs::write(&file, "fn main() {}\n").unwrap();

        let opened = open_file(&file, &[], false).expect("open");

        assert_eq!(opened.tier, FileSizeTier::Normal);
        assert!(!opened.read_only);
        assert_eq!(opened.language_id, "rust");
        assert_eq!(opened.content, "fn main() {}\n");

        cleanup(&dir);
    }

    #[test]
    fn large_file_bytes_이상이면_large_티어다() {
        let dir = temp_dir("large-bytes");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("big.txt");
        let content = "a".repeat((LARGE_FILE_BYTES) as usize);
        std::fs::write(&file, &content).unwrap();

        let opened = open_file(&file, &[], false).expect("open");

        assert_eq!(opened.tier, FileSizeTier::Large);
        assert!(!opened.read_only);

        cleanup(&dir);
    }

    #[test]
    fn large_file_lines_이상이면_large_티어다() {
        let dir = temp_dir("large-lines");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("many-lines.txt");
        let content = "x\n".repeat(LARGE_FILE_LINES + 1);
        std::fs::write(&file, &content).unwrap();

        let opened = open_file(&file, &[], false).expect("open");

        assert_eq!(opened.tier, FileSizeTier::Large);

        cleanup(&dir);
    }

    #[test]
    fn read_only_file_bytes_이상이면_readonly_티어다() {
        let dir = temp_dir("readonly");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("huge.txt");
        let content = "a".repeat((READ_ONLY_FILE_BYTES) as usize);
        std::fs::write(&file, &content).unwrap();

        let opened = open_file(&file, &[], false).expect("open");

        assert_eq!(opened.tier, FileSizeTier::ReadOnly);
        assert!(opened.read_only);

        cleanup(&dir);
    }

    #[test]
    fn refused_file_bytes_이상이면_내용을_읽지_않는다() {
        let dir = temp_dir("refused");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("massive.bin");
        let handle = std::fs::File::create(&file).unwrap();
        handle.set_len(REFUSED_FILE_BYTES).unwrap();

        let opened = open_file(&file, &[], false).expect("open");

        assert_eq!(opened.tier, FileSizeTier::Refused);
        assert!(opened.read_only);
        assert!(opened.content.is_empty());

        cleanup(&dir);
    }

    #[test]
    fn nul_바이트가_있으면_바이너리로_refused_처리된다() {
        let dir = temp_dir("binary");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("binary.dat");
        std::fs::write(&file, [0x00u8, 0x01, 0x02, 0x03]).unwrap();

        let opened = open_file(&file, &[], false).expect("open");

        assert_eq!(opened.tier, FileSizeTier::Refused);
        assert!(opened.content.is_empty());

        cleanup(&dir);
    }

    /// Long enough that the fixture spans several sniff windows, so a reader that restarted the
    /// file (or skipped the sniffed prefix) after deciding the file is text would show up as
    /// missing or duplicated content rather than passing by accident.
    const SNIFF_SPAN_LINES: u32 = 2_000;

    #[test]
    fn sniff_창을_넘는_파일도_이어읽기로_전체가_그대로_열린다() {
        let dir = temp_dir("sniff-continue");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("long.txt");
        let text: String = (0..SNIFF_SPAN_LINES).map(|index| format!("line-{index}\n")).collect();
        assert!(text.len() > BINARY_SNIFF_BYTES, "픽스처가 sniff 창보다 커야 의미가 있다");
        std::fs::write(&file, &text).unwrap();

        let opened = open_file(&file, &[], false).expect("open");

        assert_eq!(opened.tier, FileSizeTier::Normal);
        assert_eq!(opened.content, text, "sniff 로 읽은 앞부분이 빠지거나 중복되면 안 된다");
        assert_eq!(opened.line_count, SNIFF_SPAN_LINES);
        assert!(!opened.encoding_lossy);

        cleanup(&dir);
    }

    #[test]
    fn sniff_창_밖의_nul_은_바이너리로_보지_않는다() {
        let dir = temp_dir("sniff-late-nul");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("late-nul.txt");
        let mut bytes = vec![b'a'; BINARY_SNIFF_BYTES];
        bytes.push(0x00);
        std::fs::write(&file, &bytes).unwrap();

        let opened = open_file(&file, &[], false).expect("open");

        assert_ne!(opened.tier, FileSizeTier::Refused, "바이너리 판정 창은 앞부분뿐이다");
        assert_eq!(opened.content.len(), bytes.len(), "판정 창 뒤 바이트도 전부 실려야 한다");

        cleanup(&dir);
    }

    #[test]
    fn sniff_창_마지막_바이트의_nul_은_바이너리로_판정한다() {
        let dir = temp_dir("sniff-edge-nul");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("edge-nul.dat");
        let mut bytes = vec![b'a'; BINARY_SNIFF_BYTES * 2];
        bytes[BINARY_SNIFF_BYTES - 1] = 0x00;
        std::fs::write(&file, &bytes).unwrap();

        let opened = open_file(&file, &[], false).expect("open");

        assert_eq!(opened.tier, FileSizeTier::Refused);
        assert!(opened.content.is_empty());

        cleanup(&dir);
    }

    /// The extension→language mapping itself is covered exhaustively by
    /// `infra::language::language_id_for_path`'s own tests — this only checks that `open_file`
    /// actually wires its result into `OpenedFile::language_id`.
    #[test]
    fn open_file은_language_id를_infra_language에서_가져온다() {
        let dir = temp_dir("language-id");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("a.ts");
        std::fs::write(&file, "export const x = 1").unwrap();

        let opened = open_file(&file, &[], false).expect("open");

        assert_eq!(opened.language_id, "typescript");

        cleanup(&dir);
    }

    #[test]
    fn 이미_존재하는_경로에_생성하면_오류를_반환한다() {
        let dir = temp_dir("create-duplicate");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("existing.txt");
        std::fs::write(&file, "hello").unwrap();

        let result = create_entry(&file, false);
        assert!(result.is_err());

        let existing_dir = dir.join("existing-dir");
        std::fs::create_dir_all(&existing_dir).unwrap();
        let dir_result = create_entry(&existing_dir, true);
        assert!(dir_result.is_err());

        cleanup(&dir);
    }

    #[test]
    fn 존재하지_않는_경로를_삭제하면_오류를_반환한다() {
        let dir = temp_dir("delete-missing");
        std::fs::create_dir_all(&dir).unwrap();
        let missing = dir.join("does-not-exist.txt");
        let trash = taide_infra::trash::DirectoryTrash::new(dir.join("trash"));

        let result = delete_entry(&trash, &missing);

        assert!(result.is_err());
        assert!(trash.moved().unwrap().is_empty());

        cleanup(&dir);
    }

    #[test]
    fn 삭제는_주입한_휴지통으로_항목을_옮긴다() {
        let dir = temp_dir("delete-trash");
        let folder = dir.join("folder");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("inner.txt"), "inner").unwrap();
        let trash = taide_infra::trash::DirectoryTrash::new(dir.join("trash"));

        delete_entry(&trash, &folder).unwrap();

        assert!(!folder.exists());
        let moved = trash.moved().unwrap();
        assert_eq!(moved.len(), 1);
        assert_eq!(std::fs::read_to_string(moved[0].join("inner.txt")).unwrap(), "inner");

        cleanup(&dir);
    }

    const CONFLICT_TEST_FUTURE_OFFSET_MS: f64 = 86_400_000.0;

    #[test]
    fn dirty_미러는_저장하고_삭제할_수_있다() {
        let dir = temp_dir("mirror");
        std::fs::create_dir_all(&dir).unwrap();
        let paths = AppPaths::new(dir.clone());
        let project_id = ProjectId::new();
        let target = dir.join("main.rs");
        std::fs::write(&target, "on disk").unwrap();

        mirror_dirty(&paths, &project_id, &target, &target.to_string_lossy(), "dirty content").expect("mirror");
        let mirrors = list_mirrors(&paths, &project_id).expect("list");

        assert_eq!(mirrors.len(), 1);
        assert_eq!(mirrors[0].path, target.to_string_lossy().to_string());
        assert_eq!(mirrors[0].content, "dirty content");
        assert!(!mirrors[0].conflict);

        clear_mirror(&paths, &project_id, &target).expect("clear");
        let mirrors_after_clear = list_mirrors(&paths, &project_id).expect("list after clear");

        assert!(mirrors_after_clear.is_empty());

        cleanup(&dir);
    }

    #[test]
    fn 쓰는_중인_임시_파일이_있어도_미러_목록과_정리는_실패하지_않고_그_파일을_건드리지_않는다() {
        let dir = temp_dir("mirror-temp-sibling");
        std::fs::create_dir_all(&dir).unwrap();
        let paths = AppPaths::new(dir.clone());
        let project_id = ProjectId::new();
        let target = dir.join("main.rs");
        std::fs::write(&target, "on disk").unwrap();
        let tab_id = TabId::from("untitled-1".to_string());

        mirror_dirty(&paths, &project_id, &target, &target.to_string_lossy(), "dirty content").expect("mirror");
        mirror_untitled(&paths, &project_id, &tab_id, "untitled content").expect("untitled mirror");
        let in_flight = [
            persist::temp_sibling(&mirror_file_path(&paths, &project_id, &target)),
            persist::temp_sibling(&untitled_mirror_file_path(&paths, &project_id, &tab_id)),
        ];
        for path in &in_flight {
            std::fs::write(path, "").unwrap();
        }

        assert_eq!(list_mirrors(&paths, &project_id).expect("list").len(), 1);
        assert_eq!(list_untitled_mirrors(&paths, &project_id).expect("list untitled").len(), 1);
        prune_mirrors(&paths, &project_id, &[target.to_string_lossy().to_string()]).expect("prune");
        prune_untitled_mirrors(&paths, &project_id, std::slice::from_ref(&tab_id)).expect("prune untitled");

        assert!(in_flight.iter().all(|path| path.exists()));
        assert_eq!(list_mirrors(&paths, &project_id).expect("list after prune").len(), 1);
        assert_eq!(
            list_untitled_mirrors(&paths, &project_id).expect("list untitled after prune").len(),
            1
        );

        cleanup(&dir);
    }

    #[test]
    fn mirror_dirty는_호출_시점의_실제_디스크_mtime을_baseline으로_반환한다() {
        let dir = temp_dir("mirror-live-baseline");
        std::fs::create_dir_all(&dir).unwrap();
        let paths = AppPaths::new(dir.clone());
        let project_id = ProjectId::new();
        let target = dir.join("live.rs");
        std::fs::write(&target, "on disk").unwrap();
        let expected = current_modified_ms(&target);

        let returned = mirror_dirty(&paths, &project_id, &target, &target.to_string_lossy(), "dirty content").expect("mirror");

        assert_eq!(
            returned, expected,
            "mirror_dirty가 반환하는 baseline은 호출자가 넘긴 값이 아니라 호출 시점의 실제 디스크 mtime이어야 한다"
        );
        let mirrors = list_mirrors(&paths, &project_id).expect("list");
        assert!(
            !mirrors[0].conflict,
            "방금 읽은 baseline과 현재 디스크 상태가 같으므로 충돌이 아니어야 한다"
        );

        cleanup(&dir);
    }

    /// `list_mirrors`'s conflict comparison (`current_disk_modified_ms > baseline`) is exercised
    /// directly against a hand-written `MirrorFile` rather than through `mirror_dirty` — since
    /// `mirror_dirty` now derives its baseline live from disk (see its own doc comment), it can no
    /// longer be handed an artificial one, but the comparison it feeds still needs coverage for both
    /// directions independent of what wrote the mirror.
    #[test]
    fn 디스크가_baseline보다_새로우면_충돌로_판정된다() {
        let dir = temp_dir("mirror-conflict");
        std::fs::create_dir_all(&dir).unwrap();
        let paths = AppPaths::new(dir.clone());
        let project_id = ProjectId::new();
        let target = dir.join("conflict.rs");
        std::fs::write(&target, "changed on disk").unwrap();

        let mirror = MirrorFile {
            path: target.to_string_lossy().to_string(),
            content: "mirrored content".to_string(),
            saved_at_ms: now_epoch_ms(),
            disk_modified_ms: Some(0.0),
            write_id: None,
        };
        persist::write_json(&mirror_file_path(&paths, &project_id, &target), &mirror).expect("write mirror directly");
        let mirrors = list_mirrors(&paths, &project_id).expect("list");

        assert_eq!(mirrors.len(), 1);
        assert!(mirrors[0].conflict);

        cleanup(&dir);
    }

    #[test]
    fn 디스크가_baseline보다_새롭지_않으면_충돌이_아니다() {
        let dir = temp_dir("mirror-no-conflict");
        std::fs::create_dir_all(&dir).unwrap();
        let paths = AppPaths::new(dir.clone());
        let project_id = ProjectId::new();
        let target = dir.join("no-conflict.rs");
        std::fs::write(&target, "unchanged on disk").unwrap();

        let baseline = now_epoch_ms() + CONFLICT_TEST_FUTURE_OFFSET_MS;
        let mirror = MirrorFile {
            path: target.to_string_lossy().to_string(),
            content: "mirrored content".to_string(),
            saved_at_ms: now_epoch_ms(),
            disk_modified_ms: Some(baseline),
            write_id: None,
        };
        persist::write_json(&mirror_file_path(&paths, &project_id, &target), &mirror).expect("write mirror directly");
        let mirrors = list_mirrors(&paths, &project_id).expect("list");

        assert_eq!(mirrors.len(), 1);
        assert!(!mirrors[0].conflict);

        cleanup(&dir);
    }

    /// 외부 삭제(`rm`·`git checkout`)로 원본이 사라져도 초안 자체는 디스크에 남는다. 목록에서
    /// 빼 버리면 앱 안에서 그 초안에 닿을 길이 사라져, hot-exit 가 지켜 주기로 한 작업물이
    /// 사용자에겐 그냥 없어진 것이 된다.
    #[test]
    fn 원본이_사라진_미러도_source_missing_표시와_함께_목록에_남는다() {
        let dir = temp_dir("mirror-missing-disk");
        std::fs::create_dir_all(&dir).unwrap();
        let paths = AppPaths::new(dir.clone());
        let project_id = ProjectId::new();
        let target = dir.join("gone.rs");
        std::fs::write(&target, "will be deleted").unwrap();

        mirror_dirty(&paths, &project_id, &target, &target.to_string_lossy(), "mirrored content").expect("mirror");
        std::fs::remove_file(&target).unwrap();

        let mirrors = list_mirrors(&paths, &project_id).expect("list");

        assert_eq!(mirrors.len(), 1);
        assert_eq!(mirrors[0].path, target.to_string_lossy().to_string());
        assert_eq!(mirrors[0].content, "mirrored content");
        assert!(mirrors[0].source_missing);
        assert!(!mirrors[0].conflict, "없는 파일과는 충돌을 판정할 수 없다");
        assert_eq!(mirrors[0].disk_modified_ms, None);

        cleanup(&dir);
    }

    /// 살아 있는 원본은 종전대로 `source_missing` 이 아니다.
    #[test]
    fn 원본이_있는_미러는_source_missing이_아니다() {
        let dir = temp_dir("mirror-present-source");
        std::fs::create_dir_all(&dir).unwrap();
        let paths = AppPaths::new(dir.clone());
        let project_id = ProjectId::new();
        let target = dir.join("alive.rs");
        std::fs::write(&target, "on disk").unwrap();

        mirror_dirty(&paths, &project_id, &target, &target.to_string_lossy(), "draft").expect("mirror");

        let mirrors = list_mirrors(&paths, &project_id).expect("list");

        assert_eq!(mirrors.len(), 1);
        assert!(!mirrors[0].source_missing);
        assert!(mirrors[0].disk_modified_ms.is_some());

        cleanup(&dir);
    }

    /// 탭이 열려 있는 한 초안은 살아남아야 "다른 이름으로 저장" 복구가 닿는다 — 원본 부재는
    /// prune 판정에 끼어들지 않는다.
    #[test]
    fn prune_mirrors는_원본이_사라져도_keep_paths의_미러를_남긴다() {
        let dir = temp_dir("mirror-prune-missing-source");
        std::fs::create_dir_all(&dir).unwrap();
        let paths = AppPaths::new(dir.clone());
        let project_id = ProjectId::new();
        let target = dir.join("gone.rs");
        std::fs::write(&target, "will be deleted").unwrap();

        mirror_dirty(&paths, &project_id, &target, &target.to_string_lossy(), "draft").expect("mirror");
        std::fs::remove_file(&target).unwrap();

        prune_mirrors(&paths, &project_id, &[target.to_string_lossy().to_string()]).expect("prune");
        let mirrors = list_mirrors(&paths, &project_id).expect("list");

        assert_eq!(mirrors.len(), 1);
        assert!(mirrors[0].source_missing);

        cleanup(&dir);
    }

    #[test]
    fn prune_mirrors는_keep_paths에_없는_미러를_삭제한다() {
        let dir = temp_dir("mirror-prune");
        std::fs::create_dir_all(&dir).unwrap();
        let paths = AppPaths::new(dir.clone());
        let project_id = ProjectId::new();
        let keep = dir.join("keep.rs");
        let drop = dir.join("drop.rs");
        std::fs::write(&keep, "keep").unwrap();
        std::fs::write(&drop, "drop").unwrap();

        mirror_dirty(&paths, &project_id, &keep, &keep.to_string_lossy(), "keep content").expect("mirror keep");
        mirror_dirty(&paths, &project_id, &drop, &drop.to_string_lossy(), "drop content").expect("mirror drop");

        prune_mirrors(&paths, &project_id, &[keep.to_string_lossy().to_string()]).expect("prune");
        let mirrors = list_mirrors(&paths, &project_id).expect("list");

        assert_eq!(mirrors.len(), 1);
        assert_eq!(mirrors[0].path, keep.to_string_lossy().to_string());

        cleanup(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn 심볼릭_링크_경로의_미러는_원본_탭_경로로_저장되어_prune에서_살아남는다() {
        let dir = temp_dir("mirror-symlink");
        std::fs::create_dir_all(&dir).unwrap();
        let paths = AppPaths::new(dir.clone());
        let project_id = ProjectId::new();
        let real = dir.join("real.rs");
        let link = dir.join("link.rs");
        std::fs::write(&real, "on disk").unwrap();
        std::os::unix::fs::symlink(&real, &link).unwrap();

        let storage_path = std::fs::canonicalize(&link).expect("canonicalize symlink");
        let display_path = link.to_string_lossy().to_string();

        mirror_dirty(&paths, &project_id, &storage_path, &display_path, "dirty content").expect("mirror");
        let mirrors = list_mirrors(&paths, &project_id).expect("list");

        assert_eq!(mirrors.len(), 1);
        assert_eq!(
            mirrors[0].path, display_path,
            "저장된 path는 canonicalize된 실경로가 아니라 탭의 원래 경로여야 한다"
        );

        prune_mirrors(&paths, &project_id, std::slice::from_ref(&display_path)).expect("prune with tab's symlink path as keep");
        let mirrors_after_prune = list_mirrors(&paths, &project_id).expect("list after prune");

        assert_eq!(
            mirrors_after_prune.len(),
            1,
            "탭 경로(심볼릭 링크)가 keep_paths에 있으므로 살아남아야 한다"
        );

        cleanup(&dir);
    }

    #[test]
    fn untitled_미러는_탭id로_저장하고_삭제할_수_있다() {
        let dir = temp_dir("untitled-mirror");
        let paths = AppPaths::new(dir.clone());
        let project_id = ProjectId::new();
        let tab_id = TabId::new();

        mirror_untitled(&paths, &project_id, &tab_id, "draft content").expect("mirror untitled");
        let mirrors = list_untitled_mirrors(&paths, &project_id).expect("list");

        assert_eq!(mirrors.len(), 1);
        assert_eq!(mirrors[0].tab_id, tab_id);
        assert_eq!(mirrors[0].content, "draft content");

        clear_untitled_mirror(&paths, &project_id, &tab_id).expect("clear");
        let mirrors_after_clear = list_untitled_mirrors(&paths, &project_id).expect("list after clear");

        assert!(mirrors_after_clear.is_empty());

        cleanup(&dir);
    }

    #[test]
    fn prune_untitled_mirrors는_keep_tab_ids에_없는_미러를_삭제한다() {
        let dir = temp_dir("untitled-mirror-prune");
        let paths = AppPaths::new(dir.clone());
        let project_id = ProjectId::new();
        let keep_tab_id = TabId::new();
        let drop_tab_id = TabId::new();

        mirror_untitled(&paths, &project_id, &keep_tab_id, "keep content").expect("mirror keep");
        mirror_untitled(&paths, &project_id, &drop_tab_id, "drop content").expect("mirror drop");

        prune_untitled_mirrors(&paths, &project_id, std::slice::from_ref(&keep_tab_id)).expect("prune");
        let mirrors = list_untitled_mirrors(&paths, &project_id).expect("list");

        assert_eq!(mirrors.len(), 1);
        assert_eq!(mirrors[0].tab_id, keep_tab_id);

        cleanup(&dir);
    }

    #[test]
    fn 존재하지_않는_미러_삭제는_오류가_아니다() {
        let dir = temp_dir("mirror-missing");
        let paths = AppPaths::new(dir.clone());
        let project_id = ProjectId::new();

        let result = clear_mirror(&paths, &project_id, &PathBuf::from("/workspace/none.rs"));

        assert!(result.is_ok());

        cleanup(&dir);
    }

    #[test]
    fn 존재하지_않는_파일을_열면_로케일_키가_실린_not_found_다() {
        let dir = temp_dir("open-missing");
        std::fs::create_dir_all(&dir).unwrap();

        let missing = dir.join("gone.rs");
        let error = open_file(&missing, &[], false).expect_err("존재하지 않는 파일은 실패해야 한다");

        assert_eq!(error.kind(), AppErrorKind::NotFound);
        let AppError::Localized(localized) = error else {
            panic!("io 원문(No such file or directory) 대신 로케일 키가 실려야 한다");
        };
        assert_eq!(localized.key, "error.file.notFound");
        assert_eq!(
            localized.args.get("path").map(String::as_str),
            Some(missing.to_string_lossy().as_ref())
        );

        cleanup(&dir);
    }

    #[test]
    fn not_found_이_아닌_io_에러는_기존_변환을_유지한다() {
        let error = open_metadata_error(
            Path::new("/repo/a.rs"),
            std::io::Error::new(std::io::ErrorKind::PermissionDenied, "permission denied"),
        );

        assert_eq!(error.kind(), AppErrorKind::Io);
        assert!(
            !matches!(error, AppError::Localized(_)),
            "NotFound 이외의 io 에러는 로케일화 대상이 아니다"
        );
    }

    #[test]
    fn 파일_생성은_없는_부모_디렉토리를_함께_만든다() {
        let dir = temp_dir("create-nested-file");
        let target = dir.join("a").join("b").join("new.rs");

        create_entry(&target, false).expect("중첩 경로의 파일도 생성되어야 합니다");

        assert!(target.is_file());
        assert_eq!(std::fs::read(&target).unwrap(), Vec::<u8>::new(), "새 파일은 비어 있습니다");

        cleanup(&dir);
    }

    #[test]
    fn 폴더_생성은_중간_경로를_전부_만든다() {
        let dir = temp_dir("create-nested-dir");
        let target = dir.join("a").join("b").join("c");

        create_entry(&target, true).expect("중첩 폴더도 생성되어야 합니다");

        assert!(target.is_dir());

        cleanup(&dir);
    }

    #[test]
    fn 같은_경로로의_개명은_아무_일도_하지_않고_성공한다() {
        let dir = temp_dir("rename-noop");
        let file = dir.join("a.rs");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&file, b"body").unwrap();

        rename_entry(&file, &file).expect("동일 경로 개명은 no-op 성공입니다");

        assert_eq!(std::fs::read(&file).unwrap(), b"body");

        cleanup(&dir);
    }

    #[test]
    fn 개명_목적지의_없는_부모_디렉토리는_만들어진다() {
        let dir = temp_dir("rename-nested");
        let from = dir.join("a.rs");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&from, b"body").unwrap();
        let to = dir.join("moved").join("deep").join("a.rs");

        rename_entry(&from, &to).expect("중첩 목적지로도 옮겨져야 합니다");

        assert!(!from.exists());
        assert_eq!(std::fs::read(&to).unwrap(), b"body");

        cleanup(&dir);
    }

    #[test]
    fn 파일_복사는_내용을_그대로_옮기고_원본을_남긴다() {
        let dir = temp_dir("copy-file");
        let from = dir.join("a.rs");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&from, b"fn main() {}").unwrap();
        let to = dir.join("nested").join("b.rs");

        copy_entry(&from, &to).expect("파일 복사는 부모 경로까지 만들어야 합니다");

        assert_eq!(std::fs::read(&to).unwrap(), b"fn main() {}");
        assert!(from.is_file(), "복사는 원본을 남깁니다");

        cleanup(&dir);
    }

    #[test]
    fn 자기_자신으로의_복사는_경로_충돌이_아니라_자기_복사로_거부된다() {
        let dir = temp_dir("copy-self");
        let file = dir.join("a.rs");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&file, b"body").unwrap();

        let error = copy_entry(&file, &file).expect_err("자기 자신으로의 복사는 거부되어야 합니다");

        assert_eq!(error.kind(), AppErrorKind::InvalidArgument);
        match &error {
            AppError::Localized(localized) => assert_eq!(localized.key, "error.file.copyIntoSelf"),
            other => panic!("localized 에러여야 합니다: {other:?}"),
        }

        cleanup(&dir);
    }

    #[test]
    fn read_raw_는_없는_파일을_not_found_로_거부한다() {
        let dir = temp_dir("read-raw-missing");

        assert_eq!(read_raw(&dir.join("nope.bin")).unwrap_err().kind(), AppErrorKind::NotFound);
    }

    #[test]
    fn read_raw_는_미리보기_상한을_넘는_파일을_거부한다() {
        let dir = temp_dir("read-raw-large");
        let file = dir.join("big.bin");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&file, vec![0x41u8; READ_ONLY_FILE_BYTES as usize + 1]).unwrap();

        let error = read_raw(&file).expect_err("상한 초과 파일은 거부되어야 합니다");

        assert_eq!(error.kind(), AppErrorKind::InvalidArgument);
        match &error {
            AppError::Localized(localized) => assert_eq!(localized.key, "error.file.previewTooLarge"),
            other => panic!("localized 에러여야 합니다: {other:?}"),
        }

        cleanup(&dir);
    }
}
