#[cfg(feature = "debug")]
use path_facts::{FromTo, PathFacts};
use std::error::Error as StdError;
use std::fmt;
use std::io;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy)]
pub(crate) enum ErrorKind {
    #[allow(dead_code)]
    Absolute,
    OpenFile,
    CreateFile,
    CreateDir,
    SyncFile,
    SetLen,
    Metadata,
    Clone,
    SetPermissions,
    SetTimes,
    #[allow(dead_code)]
    SetTimesResolved,
    #[allow(dead_code)]
    SetTimesRaw,
    SetModified,
    Read,
    Seek,
    Write,
    Flush,
    ReadDir,
    RemoveFile,
    RemoveDir,
    Canonicalize,
    ReadLink,
    SymlinkMetadata,
    #[allow(dead_code)]
    FileExists,
    Lock,
    Unlock,

    #[cfg(windows)]
    SeekRead,
    #[cfg(windows)]
    SeekWrite,

    #[cfg(unix)]
    ReadAt,
    #[cfg(unix)]
    ReadExactAt,
    #[cfg(unix)]
    WriteAt,
    #[cfg(unix)]
    WriteAllAt,
    #[cfg(unix)]
    Chown,
    #[cfg(unix)]
    Lchown,
    #[cfg(unix)]
    Chroot,
}

/// Contains an IO error that has a file path attached.
///
/// This type is never returned directly, but is instead wrapped inside yet
/// another IO error.
#[derive(Debug)]
pub(crate) struct Error {
    kind: ErrorKind,
    source: io::Error,
    path: PathBuf,
}

impl Error {
    pub fn build(source: io::Error, kind: ErrorKind, path: impl Into<PathBuf>) -> io::Error {
        io::Error::new(
            source.kind(),
            Self {
                kind,
                source,
                path: path.into(),
            },
        )
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        use ErrorKind as E;

        let path = self.path.display();

        match self.kind {
            E::Absolute => write!(formatter, "failed to make file absolute `{}`", path),
            E::OpenFile => write!(formatter, "failed to open file `{}`", path),
            E::CreateFile => write!(formatter, "failed to create file `{}`", path),
            E::CreateDir => write!(formatter, "failed to create directory `{}`", path),
            E::SyncFile => write!(formatter, "failed to sync file `{}`", path),
            E::SetLen => write!(formatter, "failed to set length of file `{}`", path),
            E::Metadata => write!(formatter, "failed to query resolved metadata `{}`", path),
            E::Clone => write!(formatter, "failed to clone handle for file `{}`", path),
            E::SetPermissions => write!(formatter, "failed to set permissions for file `{}`", path),
            E::SetTimes => write!(formatter, "failed to set times for file `{}`", path),
            E::SetTimesResolved => write!(
                formatter,
                "failed to set times for resolved file `{}`",
                path
            ),
            E::SetTimesRaw => write!(formatter, "failed to set times for raw file `{}`", path),
            E::SetModified => write!(formatter, "failed to set modified time for file `{}`", path),
            E::Read => write!(formatter, "failed to read from file `{}`", path),
            E::Seek => write!(formatter, "failed to seek in file `{}`", path),
            E::Write => write!(formatter, "failed to write to file `{}`", path),
            E::Flush => write!(formatter, "failed to flush file `{}`", path),
            E::ReadDir => write!(formatter, "failed to read directory `{}`", path),
            E::RemoveFile => write!(formatter, "failed to remove file `{}`", path),
            E::RemoveDir => write!(formatter, "failed to remove directory `{}`", path),
            E::Canonicalize => write!(formatter, "failed to canonicalize path `{}`", path),
            E::ReadLink => write!(formatter, "failed to read symbolic link `{}`", path),
            E::SymlinkMetadata => {
                write!(formatter, "failed to query raw metadata `{}`", path)
            }
            E::FileExists => write!(formatter, "failed to check file existence `{}`", path),
            E::Lock => write!(formatter, "failed to lock `{}`", path),
            E::Unlock => write!(formatter, "failed to unlock `{}`", path),

            #[cfg(windows)]
            E::SeekRead => write!(formatter, "failed to seek and read from `{}`", path),
            #[cfg(windows)]
            E::SeekWrite => write!(formatter, "failed to seek and write to `{}`", path),

            #[cfg(unix)]
            E::ReadAt => write!(formatter, "failed to read with offset from `{}`", path),
            #[cfg(unix)]
            E::ReadExactAt => {
                write!(
                    formatter,
                    "failed to read exactly with offset from `{}`",
                    path
                )
            }
            #[cfg(unix)]
            E::WriteAt => write!(formatter, "failed to write with offset to `{}`", path),
            #[cfg(unix)]
            E::WriteAllAt => write!(formatter, "failed to write all with offset to `{}`", path),
            #[cfg(unix)]
            E::Chown => write!(formatter, "failed to chown `{}`", path),
            #[cfg(unix)]
            E::Lchown => write!(formatter, "failed to lchown `{}`", path),
            #[cfg(unix)]
            E::Chroot => write!(formatter, "failed to chroot to `{}`", path),
        }?;

        // The `expose_original_error` feature indicates the caller should display the original error
        #[cfg(not(feature = "expose_original_error"))]
        write!(formatter, ": {}", self.source)?;

        #[cfg(feature = "debug")]
        writeln!(formatter, "{}", path_facts(&self.path))?;
        Ok(())
    }
}

impl StdError for Error {
    fn cause(&self) -> Option<&dyn StdError> {
        self.source()
    }

    #[cfg(not(feature = "expose_original_error"))]
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        None
    }

    #[cfg(feature = "expose_original_error")]
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        Some(&self.source)
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum SourceDestErrorKind {
    Copy,
    HardLink,
    Rename,
    SoftLink,

    #[cfg(unix)]
    Symlink,

    #[cfg(windows)]
    SymlinkDir,
    #[cfg(windows)]
    SymlinkFile,
}

/// Error type used by functions like `fs::copy` that holds two paths.
#[derive(Debug)]
pub(crate) struct SourceDestError {
    kind: SourceDestErrorKind,
    source: io::Error,
    from_path: PathBuf,
    to_path: PathBuf,
}

impl SourceDestError {
    pub fn build(
        source: io::Error,
        kind: SourceDestErrorKind,
        from_path: impl Into<PathBuf>,
        to_path: impl Into<PathBuf>,
    ) -> io::Error {
        io::Error::new(
            source.kind(),
            Self {
                kind,
                source,
                from_path: from_path.into(),
                to_path: to_path.into(),
            },
        )
    }
}

impl fmt::Display for SourceDestError {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        let from = self.from_path.display();
        let to = self.to_path.display();
        match self.kind {
            SourceDestErrorKind::Copy => {
                write!(formatter, "failed to copy file from `{}` to `{}`", from, to)
            }
            SourceDestErrorKind::HardLink => {
                write!(
                    formatter,
                    "failed to hardlink file from `{}` to `{}`",
                    from, to
                )
            }
            SourceDestErrorKind::Rename => {
                write!(
                    formatter,
                    "failed to rename file from `{}` to `{}`",
                    from, to
                )
            }
            SourceDestErrorKind::SoftLink => {
                write!(
                    formatter,
                    "failed to softlink file from `{}` to `{}`",
                    from, to
                )
            }
            #[cfg(unix)]
            SourceDestErrorKind::Symlink => {
                write!(
                    formatter,
                    "failed to symlink file from `{}` to `{}`",
                    from, to
                )
            }

            #[cfg(windows)]
            SourceDestErrorKind::SymlinkFile => {
                write!(
                    formatter,
                    "failed to symlink file from `{}` to `{}`",
                    from, to
                )
            }
            #[cfg(windows)]
            SourceDestErrorKind::SymlinkDir => {
                write!(
                    formatter,
                    "failed to symlink dir from `{}` to `{}`",
                    from, to
                )
            }
        }?;

        // The `expose_original_error` feature indicates the caller should display the original error
        #[cfg(not(feature = "expose_original_error"))]
        write!(formatter, ": {}", self.source)?;

        #[cfg(feature = "debug")]
        writeln!(
            formatter,
            "{}",
            path_facts_source_dest(&self.from_path, &self.to_path)
        )?;

        Ok(())
    }
}

#[cfg(feature = "debug")]
pub(crate) fn path_facts_source_dest(from: &std::path::Path, to: &std::path::Path) -> String {
    format!(
        "

{}",
        FromTo::new(from, to)
    )
}

#[cfg(feature = "debug")]
pub(crate) fn path_facts(path: &std::path::Path) -> String {
    format!(
        "

{}",
        PathFacts::with_prefix("Path", path)
    )
}

impl StdError for SourceDestError {
    fn cause(&self) -> Option<&dyn StdError> {
        self.source()
    }

    #[cfg(not(feature = "expose_original_error"))]
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        None
    }

    #[cfg(feature = "expose_original_error")]
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        Some(&self.source)
    }
}

#[cfg(all(test, feature = "debug_tokio"))]
mod tests {
    use tokio::runtime::Builder;
    use tokio::task::LocalSet;

    async fn print_errors() {
        let error = crate::tokio::read("does-not-exist").await.unwrap_err();
        assert!(error.to_string().contains("does-not-exist"));

        let error = crate::tokio::rename("does-not-exist", "to")
            .await
            .unwrap_err();
        assert!(error.to_string().contains("does-not-exist"));
    }

    #[test]
    fn display_in_current_thread_runtime() {
        let runtime = Builder::new_current_thread().build().unwrap();
        runtime.block_on(print_errors());
    }

    #[test]
    fn display_in_multi_thread_runtime() {
        let runtime = Builder::new_multi_thread().build().unwrap();
        runtime.block_on(print_errors());
        runtime
            .block_on(runtime.spawn(print_errors()))
            .expect("task should not panic");
    }

    #[test]
    fn display_in_local_set() {
        let runtime = Builder::new_multi_thread().build().unwrap();
        LocalSet::new().block_on(&runtime, print_errors());
    }
}
