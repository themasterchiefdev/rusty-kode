mod support;

use rusty_kode::{Expr, Ranged, Stmt, code2ast};
use support::source_to_ast_evidence_context;

fn offsets(range: rusty_kode::TextRange) -> (u32, u32) {
    (range.start().into(), range.end().into())
}

#[test]
fn parses_representative_module_structure_names_and_literals() {
    let source = "answer = 42\n\ndef greet(name):\n    return print(name)\n";
    let tree = code2ast(source).expect("representative Python should parse");
    let evidence = source_to_ast_evidence_context("US1-AS1");

    assert_eq!(tree.len(), 2, "{evidence}");
    let Stmt::Assign(assign) = &tree[0] else {
        panic!("expected assignment: {evidence}");
    };
    let Expr::Name(target) = &assign.targets[0] else {
        panic!("expected name target: {evidence}");
    };
    assert_eq!(target.id.as_str(), "answer", "{evidence}");
    let Expr::Constant(value) = assign.value.as_ref() else {
        panic!("expected literal value: {evidence}");
    };
    assert_eq!(format!("{:?}", value.value), "Int(42)", "{evidence}");

    let Stmt::FunctionDef(function) = &tree[1] else {
        panic!("expected function definition: {evidence}");
    };
    assert_eq!(function.name.as_str(), "greet", "{evidence}");
    assert_eq!(function.body.len(), 1, "{evidence}");
}

#[test]
fn empty_whitespace_and_comment_only_sources_are_empty_modules() {
    for (case, source) in [
        ("empty", ""),
        ("whitespace", " \n\t\n"),
        ("comment", "# nothing to execute\n"),
    ] {
        let tree = code2ast(source).unwrap_or_else(|error| panic!("{case}: {error:?}"));
        assert!(
            tree.is_empty(),
            "{case}: {}",
            source_to_ast_evidence_context("US1-AS3")
        );
    }
}

#[test]
fn ranges_refer_to_the_exact_leading_multiline_and_unicode_source() {
    let source = "\n# lead\ncafé = (\n    '☕'\n)\n";
    let tree = code2ast(source).expect("position-sensitive Python should parse");
    let evidence = source_to_ast_evidence_context("US1-AS2");
    let Stmt::Assign(assign) = &tree[0] else {
        panic!("expected assignment: {evidence}");
    };
    let Expr::Name(name) = &assign.targets[0] else {
        panic!("expected Unicode name: {evidence}");
    };

    assert_eq!(name.id.as_str(), "café", "{evidence}");
    assert_eq!(offsets(name.range()), (8, 13), "{evidence}");
    assert_eq!(&source[8..13], "café", "{evidence}");
    assert_eq!(&source[22..27], "'☕'", "{evidence}");
    assert_eq!(offsets(assign.value.range()), (22, 27), "{evidence}");
}

#[test]
fn percent_in_python_syntax_strings_and_comments_is_preserved() {
    let source = "remainder = 7 % 4\ntext = '100%'\n# keep % here\n";
    let tree = code2ast(source).expect("valid percent uses should parse");
    let evidence = source_to_ast_evidence_context("US1-percent-valid");

    assert_eq!(tree.len(), 2, "{evidence}");
    assert_eq!(&source[12..17], "7 % 4", "{evidence}");
    let Stmt::Assign(first) = &tree[0] else {
        panic!("expected assignment: {evidence}");
    };
    assert_eq!(offsets(first.value.range()), (12, 17), "{evidence}");
}

#[test]
fn column_zero_percent_is_a_located_direct_parse_failure() {
    let source = "%time answer\nanswer = 42\n";
    let error = code2ast(source).expect_err("magic line must not be preprocessed");
    let evidence = source_to_ast_evidence_context("US1-percent-failure");

    assert_eq!(u32::from(error.offset), 0, "{evidence}");
}

#[test]
fn distinct_invalid_inputs_return_located_failures_without_partial_trees() {
    for (case, source, expected_offset) in [
        ("missing expression", "value =\n", 7),
        ("unclosed delimiter", "print(1\n", 8),
        ("invalid function", "def ():\n    pass\n", 4),
    ] {
        let error = code2ast(source).unwrap_err();
        assert_eq!(
            u32::from(error.offset),
            expected_offset,
            "{case}: {}",
            source_to_ast_evidence_context("US1-AS4")
        );
    }
}

#[test]
fn non_python_text_receives_only_the_direct_python_parser_outcome() {
    let source = "const answer = 42;";
    let error = code2ast(source).expect_err("JavaScript must not be dispatched");

    assert!(
        u32::from(error.offset) > 0,
        "{}",
        source_to_ast_evidence_context("US1-python-only")
    );
}
