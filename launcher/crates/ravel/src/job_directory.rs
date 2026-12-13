//! Temporary files shared by the hook processes of one managed job.
use std::io;
use std::path::Path;

use crate::private_directory::PrivateDirectory;

impl PrivateDirectory {
    pub(crate) fn for_job(prefix: &str, role: &'static str) -> io::Result<Self> {
        let parent = std::env::temp_dir().canonicalize()?;
        let protected = std::env::var_os("HOME").is_some_and(|home| {
            [".config/ravel", crate::skills::CACHE_ROOT]
                .iter()
                .any(|relative| {
                    let path = Path::new(&home).join(relative);
                    parent.starts_with(&path)
                        || path
                            .canonicalize()
                            .is_ok_and(|real| parent.starts_with(real))
                })
        });
        if protected || parent.starts_with(std::env::current_dir()?) {
            return Err(io::Error::other(
                "choose a temporary directory outside the project, Ravel configuration and skill cache",
            ));
        }
        let dir = tempfile::Builder::new()
            .prefix(prefix)
            .permissions(std::os::unix::fs::PermissionsExt::from_mode(0o700))
            .tempdir_in(parent)?;
        let mut dir = Self::new(dir, role);
        dir.record_identity()?;
        Ok(dir)
    }

    pub(crate) fn finish_job(package: Option<Self>, settled: bool) -> io::Result<()> {
        let Some(mut dir) = package else {
            return Ok(());
        };
        if !settled {
            dir.preserve();
            return Err(io::Error::other(format!(
                "managed group may still use {}. Check surviving processes before removing it",
                dir.path().display()
            )));
        }
        dir.cleanup()
    }
}
