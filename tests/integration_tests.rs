//! Integration test entry point
//!
//! This file imports all integration test modules to run them via cargo test.

#![allow(deprecated)] // covers the deprecated `Archive` facade on purpose (ticgit `9448d8`).
mod integration;
