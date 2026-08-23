use rustpython_ast::Suite;

pub use rustpython_ast::Visitor;

pub fn walk_suite<V>(visitor: &mut V, tree: Suite)
where
    V: Visitor + ?Sized,
{
    for statement in tree {
        visitor.visit_stmt(statement);
    }
}

pub trait PythonAstVisitor: Visitor + Sized {
    type ConstructorInput;

    fn construct(input: Self::ConstructorInput) -> Self;

    fn visit_ast(&mut self, tree: Suite) {
        walk_suite(self, tree);
    }

    fn from_ast(tree: Suite, input: Self::ConstructorInput) -> Self {
        let mut visitor = Self::construct(input);
        visitor.visit_ast(tree);
        visitor
    }
}
