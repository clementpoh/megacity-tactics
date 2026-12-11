//! Compile-time boundary checks (ADR 0006). Each file in `compile_fail/` must fail to
//! compile: that proves the public API refuses a write that would break a rule.
//!
//! Uses `trybuild`, which compiles each case against the real crate and checks the
//! error matches the `.stderr` file beside it.

#[test]
fn rule_breaking_writes_do_not_compile() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/compile_fail/*.rs");
}
