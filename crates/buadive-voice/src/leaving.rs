//! Quitting while a speech model is still loaded.
//!
//! The library's Metal code checks, in a destructor that runs as the process exits, that every buffer
//! was freed, and aborts otherwise. macOS then says that the app quit unexpectedly. ⌘Q and the Dock's
//! Quit end the process without returning to `main`, so the voice thread gets no chance to free its
//! model. The system reclaims that memory anyway, so the exit can simply end before the check.
use std::sync::atomic::{AtomicUsize, Ordering};

static LOADED: AtomicUsize = AtomicUsize::new(0);

/// Held while a model is being loaded or in use.
pub(crate) struct ModelInUse;

impl ModelInUse {
    pub(crate) fn new() -> Self {
        LOADED.fetch_add(1, Ordering::SeqCst);
        Self
    }
}

impl Drop for ModelInUse {
    fn drop(&mut self) {
        LOADED.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Exit handlers run last in, first out. Call this after each step that may have created the
/// library's device, so that this one runs before its destructor.
pub(crate) fn skip_library_checks_at_exit() {
    #[cfg(unix)]
    {
        unsafe extern "C" {
            fn atexit(handler: extern "C" fn()) -> std::ffi::c_int;
            fn _exit(code: std::ffi::c_int) -> !;
        }
        extern "C" fn leave() {
            if LOADED.load(Ordering::SeqCst) > 0 {
                unsafe { _exit(0) }
            }
        }
        if unsafe { atexit(leave) } != 0 {
            tracing::warn!("could not register the exit handler of the speech model");
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    /// Runs itself in a child process, because it is about how a process ends.
    #[test]
    fn quitting_with_a_loaded_model_does_not_crash() {
        const CASE: &str = "BUADIVE_LEAVING_CASE";
        extern "C" fn library_check() {
            std::process::abort();
        }
        if let Ok(case) = std::env::var(CASE) {
            unsafe extern "C" {
                fn atexit(handler: extern "C" fn()) -> std::ffi::c_int;
            }
            unsafe { atexit(library_check) };
            let model = ModelInUse::new();
            if case != "unprotected" { skip_library_checks_at_exit(); }
            if case == "freed" { drop(model); } else { std::mem::forget(model); }
            std::process::exit(0);
        }
        let ends_well = |case: &str| std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "leaving::tests::quitting_with_a_loaded_model_does_not_crash"])
            .env(CASE, case).output().unwrap().status.success();
        assert!(ends_well("loaded"));
        // Without the handler the check runs, as it did. Once the model is freed it may run again.
        assert!(!ends_well("unprotected"));
        assert!(!ends_well("freed"));
    }
}
