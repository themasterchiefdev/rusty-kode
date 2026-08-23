use rustpython_parser::{Parse, ParseError, ast};

mod raw;
mod visitor;

pub use raw::Module;
pub use visitor::{PythonAstVisitor, Visitor, walk_suite};

pub fn code2ast(source: &str) -> Result<ast::Suite, ParseError> {
    ast::Suite::parse(source, "<embedded>")
}

pub fn drop_column_zero_percent_lines(source: &str) -> String {
    source
        .split('\n')
        .filter(|line| !line.starts_with('%'))
        .collect::<Vec<_>>()
        .join("\n")
}
