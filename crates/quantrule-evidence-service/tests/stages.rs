//! Stage submission, listing, detail, artifacts, cancellation, and cleanup.
//!
//! The cases are grouped under `stage_cases`; the shared in-process harness is
//! in `stage_support`, and the support module holds the response readers.

mod common;
mod stage_cases;
mod stage_support;
