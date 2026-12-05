//! Filesystem abstraction used by read-only discovery and fixture tests.

use std::io;
use std::path::{Path, PathBuf};

/// Read-only filesystem operations used by the probe.
pub trait FsProvider {
    /// Reads a UTF-8 file.
    fn read_to_string(&self, path: &Path) -> io::Result<String>;
    /// Reads a symlink target.
    fn read_link(&self, path: &Path) -> io::Result<PathBuf>;
    /// Lists a directory in deterministic order.
    fn read_dir(&self, path: &Path) -> io::Result<Vec<PathBuf>>;
    /// Returns whether a path exists.
    fn exists(&self, path: &Path) -> bool;
}

/// Real host filesystem.
#[derive(Debug, Default, Clone, Copy)]
pub struct RealFs;

impl FsProvider for RealFs {
    fn read_to_string(&self, path: &Path) -> io::Result<String> {
        std::fs::read_to_string(path)
    }

    fn read_link(&self, path: &Path) -> io::Result<PathBuf> {
        std::fs::read_link(path)
    }

    fn read_dir(&self, path: &Path) -> io::Result<Vec<PathBuf>> {
        let mut paths = Vec::new();
        for entry in std::fs::read_dir(path)? {
            paths.push(entry?.path());
        }
        paths.sort();
        Ok(paths)
    }

    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }
}

/// Filesystem rooted at a fixture directory.
#[derive(Debug, Clone)]
pub struct RootedFs {
    root: PathBuf,
}

impl RootedFs {
    /// Creates a rooted view. Paths such as `/sys/bus/pci` map under `root/sys/bus/pci`.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn physical(&self, path: &Path) -> PathBuf {
        if let Ok(relative) = path.strip_prefix("/") {
            self.root.join(relative)
        } else {
            self.root.join(path)
        }
    }

    fn logical(&self, path: &Path) -> PathBuf {
        match path.strip_prefix(&self.root) {
            Ok(relative) => Path::new("/").join(relative),
            Err(_) => path.to_path_buf(),
        }
    }
}

impl FsProvider for RootedFs {
    fn read_to_string(&self, path: &Path) -> io::Result<String> {
        std::fs::read_to_string(self.physical(path))
    }

    fn read_link(&self, path: &Path) -> io::Result<PathBuf> {
        std::fs::read_link(self.physical(path))
    }

    fn read_dir(&self, path: &Path) -> io::Result<Vec<PathBuf>> {
        let mut paths = Vec::new();
        for entry in std::fs::read_dir(self.physical(path))? {
            paths.push(self.logical(&entry?.path()));
        }
        paths.sort();
        Ok(paths)
    }

    fn exists(&self, path: &Path) -> bool {
        self.physical(path).exists()
    }
}
