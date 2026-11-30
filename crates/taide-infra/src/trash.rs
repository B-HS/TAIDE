use std::path::PathBuf;

use taide_model::error::{AppError, AppResult};

/// Moves workspace entries somewhere they can still be recovered from, the way a file manager's
/// delete does. App state holds one, so every delete path (explorer, workspace edits, remote file
/// commands, Git discard of untracked files) moves entries through the same injected port.
pub trait Trash: Send + Sync {
    fn move_to_trash(&self, paths: &[PathBuf]) -> AppResult<()>;
}

/// [`Trash`] that moves each entry to `directory/<move index>/<entry name>` instead of the user's
/// trash, so a deletion can run for real and its result can be inspected afterwards. A symbolic
/// link moves as the link itself, like the system trash.
pub struct DirectoryTrash {
    directory: PathBuf,
}

impl DirectoryTrash {
    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
        }
    }

    /// Every entry moved into this directory so far, in move order.
    pub fn moved(&self) -> AppResult<Vec<PathBuf>> {
        let mut slots = match std::fs::read_dir(&self.directory) {
            Ok(entries) => entries
                .filter_map(|entry| {
                    let entry = entry.ok()?;
                    let index = entry.file_name().to_str()?.parse::<usize>().ok()?;
                    Some((index, entry.path()))
                })
                .collect::<Vec<_>>(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error.into()),
        };
        slots.sort_by_key(|(index, _)| *index);
        let mut moved = Vec::new();
        for (_, slot) in slots {
            for entry in std::fs::read_dir(slot)? {
                moved.push(entry?.path());
            }
        }
        Ok(moved)
    }

    fn reserve_slot(&self) -> AppResult<PathBuf> {
        std::fs::create_dir_all(&self.directory)?;
        let mut index = 0_usize;
        loop {
            let slot = self.directory.join(index.to_string());
            match std::fs::create_dir(&slot) {
                Ok(()) => return Ok(slot),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => index += 1,
                Err(error) => return Err(error.into()),
            }
        }
    }
}

impl Trash for DirectoryTrash {
    fn move_to_trash(&self, paths: &[PathBuf]) -> AppResult<()> {
        for path in paths {
            let name = path
                .file_name()
                .ok_or_else(|| AppError::InvalidArgument(format!("cannot move a path without a name to trash: {}", path.display())))?;
            std::fs::symlink_metadata(path)?;
            std::fs::rename(path, self.reserve_slot()?.join(name))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("taide-infra-trash-{name}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn 같은_이름의_항목도_이동_순서대로_따로_보관한다() {
        let dir = temp_dir("order");
        let trash = DirectoryTrash::new(dir.join("trash"));
        let first = dir.join("a").join("same.txt");
        let second = dir.join("b").join("same.txt");
        for (path, content) in [(&first, "first"), (&second, "second")] {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, content).unwrap();
        }

        trash.move_to_trash(&[first.clone(), second.clone()]).unwrap();

        assert!(!first.exists() && !second.exists());
        let moved = DirectoryTrash::new(dir.join("trash")).moved().unwrap();
        let contents = moved.iter().map(|path| std::fs::read_to_string(path).unwrap()).collect::<Vec<_>>();
        assert_eq!(contents, ["first", "second"]);
        assert!(moved.iter().all(|path| path.file_name() == first.file_name()));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn 없는_경로는_오류이고_보관_자리를_남기지_않는다() {
        let dir = temp_dir("missing");
        let trash = DirectoryTrash::new(dir.join("trash"));

        assert!(trash.move_to_trash(&[dir.join("missing.txt")]).is_err());

        assert!(trash.moved().unwrap().is_empty());
        assert!(!dir.join("trash").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn 링크는_링크만_옮기고_대상은_남긴다() {
        let dir = temp_dir("link");
        let target = dir.join("target.txt");
        let link = dir.join("link.txt");
        std::fs::write(&target, "original").unwrap();
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let trash = DirectoryTrash::new(dir.join("trash"));

        trash.move_to_trash(std::slice::from_ref(&link)).unwrap();

        assert!(link.symlink_metadata().is_err());
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "original");
        assert!(trash.moved().unwrap()[0].symlink_metadata().unwrap().is_symlink());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
