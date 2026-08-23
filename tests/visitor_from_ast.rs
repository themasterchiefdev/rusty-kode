mod support;

use rusty_kode::{Expr, PythonAstVisitor, Stmt, Visitor, code2ast};

use support::{RecordingAstVisitor, VisitorConstructionInput, visitor_from_ast_evidence_context};

#[derive(Debug, PartialEq, Eq)]
struct DefaultVisitAstVisitor {
    observations: Vec<&'static str>,
}

impl PythonAstVisitor for DefaultVisitAstVisitor {
    type ConstructorInput = ();

    fn construct((): Self::ConstructorInput) -> Self {
        Self {
            observations: Vec::new(),
        }
    }
}

impl Visitor for DefaultVisitAstVisitor {
    fn visit_stmt(&mut self, node: Stmt) {
        self.observations.push(match &node {
            Stmt::Assign(_) => "stmt:assign",
            Stmt::If(_) => "stmt:if",
            _ => "stmt:other",
        });
        self.generic_visit_stmt(node);
    }

    fn visit_expr(&mut self, node: Expr) {
        self.observations.push(match &node {
            Expr::Name(_) => "expr:name",
            Expr::Constant(_) => "expr:constant",
            Expr::BinOp(_) => "expr:bin-op",
            _ => "expr:other",
        });
        self.generic_visit_expr(node);
    }
}

#[test]
fn default_visit_ast_recursively_dispatches_a_nested_suite() {
    let evidence = visitor_from_ast_evidence_context("US1-AS2");
    let tree = code2ast("answer = 1\nif answer:\n    result = answer + 2\n")
        .unwrap_or_else(|error| panic!("{evidence}: fixture must parse: {error}"));

    let visitor = DefaultVisitAstVisitor::from_ast(tree, ());

    assert_eq!(
        visitor.observations,
        vec![
            "stmt:assign",
            "expr:name",
            "expr:constant",
            "stmt:if",
            "expr:name",
            "stmt:assign",
            "expr:name",
            "expr:bin-op",
            "expr:name",
            "expr:constant",
        ],
        "{evidence}"
    );
}

#[test]
fn factory_matches_manual_visitation_for_a_nested_suite() {
    let evidence = visitor_from_ast_evidence_context("US1-AS1,US1-AS2");
    let tree = code2ast("answer = 1\nif answer:\n    result = answer + 2\n")
        .unwrap_or_else(|error| panic!("{evidence}: fixture must parse: {error}"));
    let (factory_input, factory_constructions) = VisitorConstructionInput::new("nested");
    let (manual_input, manual_constructions) = VisitorConstructionInput::new("nested");

    let factory_visitor = RecordingAstVisitor::from_ast(tree.clone(), factory_input);
    let mut manual_visitor = RecordingAstVisitor::construct(manual_input);
    manual_visitor.visit_ast(tree);

    assert_eq!(factory_constructions.get(), 1, "{evidence}");
    assert_eq!(manual_constructions.get(), 1, "{evidence}");
    assert_eq!(factory_visitor.marker, "nested", "{evidence}");
    assert!(factory_visitor.completed, "{evidence}");
    assert_eq!(factory_visitor, manual_visitor, "{evidence}");
    assert_eq!(
        factory_visitor.observations,
        vec![
            "suite:enter",
            "stmt:assign",
            "expr:name",
            "expr:constant",
            "stmt:if",
            "expr:name",
            "stmt:assign",
            "expr:name",
            "expr:bin-op",
            "expr:name",
            "expr:constant",
            "suite:complete",
        ],
        "{evidence}"
    );
}

#[test]
fn factory_visits_the_root_of_an_empty_suite_without_children() {
    let evidence = visitor_from_ast_evidence_context("US1-AS1,US1-AS3");
    let tree = code2ast("")
        .unwrap_or_else(|error| panic!("{evidence}: empty fixture must parse: {error}"));
    let (factory_input, factory_constructions) = VisitorConstructionInput::new("empty");
    let (manual_input, manual_constructions) = VisitorConstructionInput::new("empty");

    let factory_visitor = RecordingAstVisitor::from_ast(tree.clone(), factory_input);
    let mut manual_visitor = RecordingAstVisitor::construct(manual_input);
    manual_visitor.visit_ast(tree);

    assert_eq!(factory_constructions.get(), 1, "{evidence}");
    assert_eq!(manual_constructions.get(), 1, "{evidence}");
    assert_eq!(factory_visitor.marker, "empty", "{evidence}");
    assert!(factory_visitor.completed, "{evidence}");
    assert_eq!(factory_visitor, manual_visitor, "{evidence}");
    assert_eq!(
        factory_visitor.observations,
        vec!["suite:enter", "suite:complete"],
        "{evidence}"
    );
}
