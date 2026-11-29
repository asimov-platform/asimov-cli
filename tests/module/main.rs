mod config;
mod doc;
mod install;
mod output;

/// The keyring backend for the CLI under test: private files in the sandbox
/// on Unix, and the native keyring elsewhere, where no file backend exists.
const KEYRING_BACKEND: &str = if cfg!(unix) { "file" } else { "native" };
