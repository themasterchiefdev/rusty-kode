#![allow(dead_code)]

use std::{
    cell::{Cell, RefCell},
    ffi::OsString,
    io::{self, Cursor, Read},
    process::{Command, Output},
    rc::Rc,
};

use rusty_kode::{MetricInput, MetricInputOrigin};

use rusty_kode::{Expr, PythonAstVisitor, Stmt, Suite, Visitor, walk_suite};

pub const FEATURE_ID: &str = "MET-003";
pub const AZURE_WORK_ITEM: u32 = 243;
pub const RADON_REFERENCE: &str = "54b88e5878b2724bf4d77f97349588b811abdff2";

pub const VERSION_FEATURE_ID: &str = "MET-004";
pub const VERSION_AZURE_WORK_ITEM: u32 = 244;

pub fn run_rusty_kode_with_version() -> Output {
    Command::new(env!("CARGO_BIN_EXE_rusty-kode"))
        .arg("--version")
        .output()
        .expect("MET-004 acceptance binary should be executable")
}

pub fn version_evidence_context() -> String {
    format!(
        "feature={VERSION_FEATURE_ID}, azure_work_item={VERSION_AZURE_WORK_ITEM}, reference={RADON_REFERENCE}"
    )
}

pub fn run_rusty_kode_without_arguments() -> Output {
    Command::new(env!("CARGO_BIN_EXE_rusty-kode"))
        .output()
        .expect("MET-003 acceptance binary should be executable")
}

pub fn combined_output(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

pub fn evidence_context() -> String {
    format!("feature={FEATURE_ID}, azure_work_item={AZURE_WORK_ITEM}, reference={RADON_REFERENCE}")
}

pub const STANDARD_INPUT_FEATURE_ID: &str = "MET-007";
pub const STANDARD_INPUT_AZURE_WORK_ITEM: u32 = 247;

pub const PYTHON_EXTENSION_FEATURE_ID: &str = "MET-009";
pub const PYTHON_EXTENSION_AZURE_WORK_ITEM: u32 = 249;

pub const PYTHON_SHEBANG_FEATURE_ID: &str = "MET-010";
pub const PYTHON_SHEBANG_AZURE_WORK_ITEM: u32 = 250;

pub const TYPED_CONFIG_FEATURE_ID: &str = "MET-020";
pub const TYPED_CONFIG_AZURE_WORK_ITEM: u32 = 260;

pub const IPYTHON_MAGIC_STRIPPING_FEATURE_ID: &str = "MET-029";
pub const IPYTHON_MAGIC_STRIPPING_AZURE_WORK_ITEM: u32 = 269;

pub const SOURCE_TO_AST_FEATURE_ID: &str = "MET-085";
pub const SOURCE_TO_AST_AZURE_WORK_ITEM: u32 = 325;

pub const VISITOR_FROM_AST_FEATURE_ID: &str = "MET-087";
pub const VISITOR_FROM_AST_AZURE_WORK_ITEM: u32 = 327;

pub const RAW_MODULE_FEATURE_ID: &str = "MET-090";
pub const RAW_MODULE_AZURE_WORK_ITEM: u32 = 330;

pub fn raw_module_evidence_context() -> String {
    format!(
        "feature={RAW_MODULE_FEATURE_ID}, azure_work_item={RAW_MODULE_AZURE_WORK_ITEM}, reference={RADON_REFERENCE}, scenarios=US1-AS1,US1-AS2,US1-AS3,US1-AS4,US1-AS5"
    )
}

pub fn visitor_from_ast_evidence_context(scenarios: &str) -> String {
    format!(
        "feature={VISITOR_FROM_AST_FEATURE_ID}, azure_work_item={VISITOR_FROM_AST_AZURE_WORK_ITEM}, reference={RADON_REFERENCE}, scenarios={scenarios}"
    )
}

#[derive(Clone)]
pub struct VisitorConstructionInput {
    pub marker: String,
    pub constructions: Rc<Cell<usize>>,
}

impl VisitorConstructionInput {
    pub fn new(marker: &str) -> (Self, Rc<Cell<usize>>) {
        let constructions = Rc::new(Cell::new(0));
        (
            Self {
                marker: marker.to_owned(),
                constructions: Rc::clone(&constructions),
            },
            constructions,
        )
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct RecordingAstVisitor {
    pub marker: String,
    pub construction_number: usize,
    pub observations: Vec<&'static str>,
    pub completed: bool,
}

impl PythonAstVisitor for RecordingAstVisitor {
    type ConstructorInput = VisitorConstructionInput;

    fn construct(input: Self::ConstructorInput) -> Self {
        let construction_number = input.constructions.get() + 1;
        input.constructions.set(construction_number);
        Self {
            marker: input.marker,
            construction_number,
            observations: Vec::new(),
            completed: false,
        }
    }

    fn visit_ast(&mut self, tree: Suite) {
        self.observations.push("suite:enter");
        walk_suite(self, tree);
        self.observations.push("suite:complete");
        self.completed = true;
    }
}

impl Visitor for RecordingAstVisitor {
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

pub fn standard_input_evidence_context() -> String {
    format!(
        "feature={STANDARD_INPUT_FEATURE_ID}, azure_work_item={STANDARD_INPUT_AZURE_WORK_ITEM}, reference={RADON_REFERENCE}"
    )
}

pub fn python_extension_evidence_context() -> String {
    format!(
        "feature={PYTHON_EXTENSION_FEATURE_ID}, azure_work_item={PYTHON_EXTENSION_AZURE_WORK_ITEM}, reference={RADON_REFERENCE}"
    )
}

pub fn python_shebang_evidence_context() -> String {
    format!(
        "feature={PYTHON_SHEBANG_FEATURE_ID}, azure_work_item={PYTHON_SHEBANG_AZURE_WORK_ITEM}, reference={RADON_REFERENCE}"
    )
}

pub fn typed_config_evidence_context() -> String {
    format!(
        "feature={TYPED_CONFIG_FEATURE_ID}, azure_work_item={TYPED_CONFIG_AZURE_WORK_ITEM}, reference={RADON_REFERENCE}"
    )
}

pub fn ipython_magic_stripping_evidence_context() -> String {
    format!(
        "feature={IPYTHON_MAGIC_STRIPPING_FEATURE_ID}, azure_work_item={IPYTHON_MAGIC_STRIPPING_AZURE_WORK_ITEM}, reference={RADON_REFERENCE}"
    )
}

pub fn source_to_ast_evidence_context(scenario: &str) -> String {
    format!(
        "feature={SOURCE_TO_AST_FEATURE_ID}, azure_work_item={SOURCE_TO_AST_AZURE_WORK_ITEM}, reference={RADON_REFERENCE}, scenario={scenario}"
    )
}

pub struct CountingReader {
    inner: Cursor<Vec<u8>>,
    accesses: Rc<Cell<usize>>,
}

impl CountingReader {
    pub fn new(source: &str) -> (Self, Rc<Cell<usize>>) {
        let accesses = Rc::new(Cell::new(0));
        (
            Self {
                inner: Cursor::new(source.as_bytes().to_vec()),
                accesses: Rc::clone(&accesses),
            },
            accesses,
        )
    }
}

impl Read for CountingReader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.accesses.set(self.accesses.get() + 1);
        self.inner.read(buffer)
    }
}

pub struct FailingReader;

impl Read for FailingReader {
    fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::new(
            io::ErrorKind::BrokenPipe,
            "injected standard-input failure",
        ))
    }
}

pub struct PanicOnRead;

impl Read for PanicOnRead {
    fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
        panic!("non-standard input routing must not read standard input")
    }
}

#[derive(Clone, Default)]
pub struct RecordingMetricInputConsumer {
    inputs: Rc<RefCell<Vec<MetricInput>>>,
}

impl RecordingMetricInputConsumer {
    pub fn inputs(&self) -> Rc<RefCell<Vec<MetricInput>>> {
        Rc::clone(&self.inputs)
    }

    pub fn origins(&self) -> Vec<MetricInputOrigin> {
        self.inputs
            .borrow()
            .iter()
            .map(MetricInput::origin)
            .collect()
    }
}

impl rusty_kode::MetricInputConsumer for RecordingMetricInputConsumer {
    fn consume(&mut self, input: MetricInput) {
        self.inputs.borrow_mut().push(input);
    }
}

#[derive(Clone, Default)]
pub struct RecordingNonStandardInputDelegate {
    delegated_paths: Rc<RefCell<Vec<Vec<OsString>>>>,
}

impl RecordingNonStandardInputDelegate {
    pub fn delegated_paths(&self) -> Rc<RefCell<Vec<Vec<OsString>>>> {
        Rc::clone(&self.delegated_paths)
    }
}

impl rusty_kode::NonStandardInputDelegate for RecordingNonStandardInputDelegate {
    fn discover(&mut self, paths: &[OsString]) {
        self.delegated_paths.borrow_mut().push(paths.to_vec());
    }
}
