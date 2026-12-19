use std::fmt::Display;

use crate::{
    object::ObjectKind,
    span::Span,
    utils::{self, display_bytes},
};

pub type Result<T> = std::result::Result<T, ProgramErrorKind>;

#[derive(Debug, Clone)]
pub enum ProgramErrorKind {
    StackError(usize),
    FunctionExists(&'static [u8]),
    VariableExists(&'static [u8]),
    TempPush,
    TypeError(ObjectKind, ObjectKind), // wanted, given
    ParsingError(String),
    Overflow(i64, i64),
    IntegerToUnsigned,
    ListIndexError(usize, usize), // index, length
    ConstantExists(&'static [u8]),
    IterNext(usize), // index, length
    IterPrevious,    // index, length
    TodoError,
    DoneAddress,
    RustObjectBinOp,
    DivByZero,
    OutOfBounds,
}

impl Display for ProgramErrorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProgramErrorKind::StackError(n) => write!(
                f,
                "expected {n} object{} on the stack",
                if n > &1 { "s" } else { "" }
            ),
            ProgramErrorKind::FunctionExists(items) => write!(
                f,
                "function '{}' does not exist",
                utils::display_bytes(items)
            ),
            ProgramErrorKind::VariableExists(items) => write!(
                f,
                "variable '{}' does not exist",
                utils::display_bytes(items)
            ),
            ProgramErrorKind::TempPush => write!(f, "no item found in temp register"),
            ProgramErrorKind::TypeError(wanted, given) => {
                write!(f, "wanted a type '{}', was given {}", wanted, given)
            }
            ProgramErrorKind::ParsingError(string) => {
                write!(f, "could not parse as literal \n >>>\t{string}\t<<<")
            }
            ProgramErrorKind::Overflow(left, right) => write!(
                f,
                "attempt with overflow \n   left: {left:?}\n   right: {right:?}"
            ),
            ProgramErrorKind::IntegerToUnsigned => {
                write!(f, "attempt to use an integer as unsigned")
            }
            ProgramErrorKind::ListIndexError(idx, len) => write!(
                f,
                "index '{}' does not appear in a list of {} length",
                idx, len
            ),
            ProgramErrorKind::IterNext(len) => {
                write!(f, "can not get next in a list of {} length", len)
            }
            ProgramErrorKind::IterPrevious => write!(f, "can not get previous",),
            ProgramErrorKind::ConstantExists(bytes) => {
                write!(f, "constant '{}' does not exist", display_bytes(bytes))
            }
            ProgramErrorKind::TodoError => {
                write!(f, "there is an error here, but im not sure what it is")
            }
            ProgramErrorKind::DoneAddress => write!(f, "somehow there's no done address to go to"),
            ProgramErrorKind::RustObjectBinOp => write!(
                f,
                "left and right types are mismatched, implement your own binary op"
            ),
            ProgramErrorKind::DivByZero => todo!(),
            ProgramErrorKind::OutOfBounds => todo!(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ProgramError(pub ProgramErrorKind, pub Span);

impl Display for ProgramError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}\ndetail:\n {}", self.0, self.1)
    }
}
