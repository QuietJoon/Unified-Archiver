#![allow(clippy::duplicate_mod)]
//! Contract test entry point
//!
//! Imports all contract test modules to run them via cargo test.
//! Contract tests validate the APIs defined in specs/001-unified-archive/contracts/.

#![allow(deprecated)] // covers the deprecated `Archive` facade on purpose (ticgit `9448d8`).
mod contract;
