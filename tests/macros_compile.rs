#[test]
fn macro_compile_failures() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/ui/square_invalid.rs");
    t.compile_fail("tests/ui/fen_invalid.rs");
    t.compile_fail("tests/ui/pgn_invalid.rs");
    t.compile_fail("tests/ui/pgn_invalid_fen.rs");
}
