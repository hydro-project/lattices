// Compiler diagnostics differ between stable and nightly (and between releases), so the expected
// `.stderr` files are only kept for the pinned stable toolchain in `rust-toolchain.toml`. CI skips
// this test by name (`--skip compile_fail`) when testing against other toolchains.
#[rustversion::attr(
    not(stable),
    ignore = "compile-fail `.stderr` files target stable rustc"
)]
#[test]
fn compile_fail() {
    trybuild::TestCases::new().compile_fail("tests/compile-fail/*.rs");
}
