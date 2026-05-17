//! Small helper crate for splitting delimited records.
//!
//! The `fsplit` binary in `src/main.rs` is a thin wrapper around
//! [`splitter`], so the CLI and the library always share one parser.

pub mod splitter;

pub use splitter::{quote_field, split_record, split_records, SplitError};
