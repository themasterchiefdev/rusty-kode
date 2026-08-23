mod support;

use rusty_kode::drop_column_zero_percent_lines;
use support::ipython_magic_stripping_evidence_context;

#[test]
fn prepares_notebook_source_by_dropping_only_column_zero_percent_lines() {
    let cases = [
        ("one match", "a = 1\n%time a\nprint(a)", "a = 1\nprint(a)"),
        ("match at end", "a = 1\n%time a", "a = 1"),
        (
            "multiple and consecutive matches",
            "%load_ext foo\na = 1\n%time a\n%who\nprint(a)",
            "a = 1\nprint(a)",
        ),
        ("no match", "a = 1\nprint(a)", "a = 1\nprint(a)"),
        ("empty source", "", ""),
        ("percent only", "%time a", ""),
        ("percent only with final newline", "%time a\n", ""),
        ("retained final newline", "a = 1\n", "a = 1\n"),
        (
            "blank segments",
            "a = 1\n\n%time a\n\nprint(a)",
            "a = 1\n\n\nprint(a)",
        ),
        ("leading space", " %time a", " %time a"),
        ("leading tab", "\t%time a", "\t%time a"),
        ("shell escape", "!pwd", "!pwd"),
        ("later percent", "ratio = value % 2", "ratio = value % 2"),
        (
            "unicode",
            "café = '☕'\n%time café\nprint(café)",
            "café = '☕'\nprint(café)",
        ),
        (
            "carriage return content",
            "a = 1\r\n%time a\r\nprint(a)",
            "a = 1\r\nprint(a)",
        ),
        ("cell magic header only", "%%bash\necho ok", "echo ok"),
    ];

    for (case, source, expected) in cases {
        assert_eq!(
            drop_column_zero_percent_lines(source),
            expected,
            "{case}: {}",
            ipython_magic_stripping_evidence_context()
        );
    }
}
