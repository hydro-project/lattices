// Compiler diagnostics differ between stable and nightly, so the expected `.stderr` files are only
// kept for the pinned stable toolchain.
#[rustversion::attr(
    not(stable),
    ignore = "compile-fail `.stderr` files target stable rustc"
)]
#[test]
fn test_all() {
    trybuild::TestCases::new().compile_fail("tests/compile-fail/*.rs");
}
