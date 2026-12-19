use crate::{error::ProgramErrorKind, memory::stack::Stack, object::Object};

#[derive(Clone)]
pub struct Frame {
    pub base: usize,
    pub return_address: (usize, usize),
    pub internal: Stack<Object>,
}

impl Frame {
    pub fn new(base: usize, return_block: usize, return_pc: usize) -> Self {
        Frame {
            base,
            return_address: (return_block, return_pc),
            internal: Stack::new(),
        }
    }

    pub fn push_internal(&mut self, obj: Object) {
        self.internal.push(obj)
    }

    pub fn pop_internal(&mut self) -> Result<Object, ProgramErrorKind> {
        self.internal.pop()
    }

    pub fn last_internal(&self) -> Object {
        *self.internal.last_unchecked()
    }
}
