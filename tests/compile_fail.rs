//! Checks that every `// COMPILE ERROR` in the examples really fails to compile,
//! with the error shown in its `.stderr` snapshot.
//!
//! Run with `cargo test`. After a rustc upgrade changes the wording, regenerate the
//! snapshots with `TRYBUILD=overwrite cargo test` and review the diff.

#[test]
fn compile_fail() {
    trybuild::TestCases::new().compile_fail("tests/compile_fail/*.rs");
}
