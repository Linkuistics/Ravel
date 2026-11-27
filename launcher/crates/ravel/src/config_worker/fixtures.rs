//! Private launch seam for process-isolated unit fixtures: the program that the
//! shared front launches in place of Ravel's own binary. Never compiled into
//! the installed executable.
use std::cell::RefCell;
use std::path::PathBuf;

thread_local! {
    static EXECUTABLE: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

pub(crate) fn executable() -> Option<PathBuf> {
    EXECUTABLE.with(|value| value.borrow().clone())
}

pub(crate) fn use_executable(program: PathBuf) {
    EXECUTABLE.with(|value| *value.borrow_mut() = Some(program));
}
