use std::{alloc::Layout, collections::HashMap, fs::File, io, time::Instant};

use crate::{
    error::{ProgramError, ProgramErrorKind},
    frame::Frame,
    memory::{
        self, Dropless,
        list::{List, ListIter},
        stack::Stack,
    },
    modules::io::Io,
    object::{Object, ObjectKind},
    operation::{Instruction, Operation, Response},
    program::Program,
    span::Span,
};

pub struct VM {
    pub program: Program,
    pub current_block: usize,
    pub counter: usize,
    pub call_stack: Stack<Frame>,
    pub obj_stack: Stack<Object>,
    pub temp: Option<Object>,
    pub debug: bool,
    pub locals: Vec<Object>,
    pub io: Io,
    pub heap: Dropless,
}

impl VM {
    pub fn new(program: Program, debug: bool) -> Self {
        let mut call_stack: Stack<Frame> = Stack::new();
        call_stack.push(Frame::new(0, 0, program.instructions.len()));

        // TODO you can just assume the greatest number in a push_many_const or duplicate_many_times
        call_stack.allocate(1_000_000);
        VM {
            call_stack,
            current_block: 0,
            counter: 0,
            program,
            obj_stack: Stack::new(),
            temp: None,
            debug,
            locals: vec![],
            io: Io::new(),
            heap: Default::default(),
        }
    }

    pub fn create_object(&mut self, name: &'static [u8]) -> Response {
        if let Some(Instruction::Object(_name, arity, block)) =
            self.program.constructors.get(name).cloned()
        {
            let obj = Object::new_data(Box::into_raw(Box::new(HashMap::new())));
            if self.obj_stack.len() >= arity {
                self.obj_stack.push(obj);
                let old = (self.current_block, self.counter);
                self.current_block = block;
                self.counter = 0;
                self.run();
                self.current_block = old.0;
                self.counter = old.1;
                Response::Ok
            } else {
                Response::Error(ProgramErrorKind::StackError(arity))
            }
        } else {
            Response::Error(ProgramErrorKind::TodoError)
        }
    }

    pub fn call(&mut self, idx: usize) -> Response {
        let obj = self.get_local(idx);
        match obj.kind {
            ObjectKind::Instruction
                if let Instruction::ExternFunc(_name, arity, func) = obj.instruction() =>
            {
                // println!("{_name:?}: {arity}");
                let frame = Frame::new(self.locals.len(), self.current_block, self.counter);
                self.call_stack.push(frame.clone());
                let args = {
                    match self.obj_stack.pop_n(arity) {
                        Ok(ts) => ts,
                        Err(_) => return Response::Error(ProgramErrorKind::StackError(arity)),
                    }
                };
                let res = func(args);
                match res {
                    Response::ExternReturn(maybe_obj) => {
                        if let Some(obj) = maybe_obj {
                            self.obj_stack.push(obj);
                        }
                        let frame = self.call_stack.pop().unwrap();
                        self.goto(frame.return_address);
                        Response::Ok
                    }
                    _ => res,
                }
            }

            ObjectKind::Instruction
                if let Instruction::Func(_name, arity, block) = obj.instruction() =>
            {
                match unsafe { self.obj_stack.last_n(arity) } {
                    Ok(ts) => ts,
                    Err(_) => return Response::Error(ProgramErrorKind::StackError(arity)),
                };
                let frame = Frame::new(self.locals.len(), self.current_block, self.counter);
                self.call_stack.push(frame);
                self.goto((block, 0));
                // self.run();
                Response::Ok
            }
            e => {
                println!("{obj}");
                panic!();
            }
        }
    }

    pub fn call_op(&mut self, op: Instruction) -> Response {
        match op {
            Instruction::ExternFunc(_name, arity, func) => {
                // println!("{_name:?}: {arity}");
                let frame = Frame::new(self.locals.len(), self.current_block, self.counter);
                self.call_stack.push(frame);
                let args = {
                    match self.obj_stack.pop_n(arity) {
                        Ok(ts) => ts,
                        Err(_) => return Response::Error(ProgramErrorKind::StackError(arity)),
                    }
                };
                return func(args);
            }

            Instruction::Func(_name, arity, block) => {
                match unsafe { self.obj_stack.last_n(arity) } {
                    Ok(ts) => ts,
                    Err(_) => return Response::Error(ProgramErrorKind::StackError(arity)),
                };
                let frame = Frame::new(self.locals.len(), self.current_block, self.counter);
                self.call_stack.push(frame);
                self.goto((block, 0));
                Response::Ok
            }
            e => {
                panic!("{e}");
            }
        }
    }

    pub fn from_string(text: String, debug: bool) -> Self {
        let program = Program::from_string(text);
        Self::new(program, debug)
    }
    pub fn from_file(file: &mut File, debug: bool) -> io::Result<Self> {
        let program = Program::from_file(file)?;
        Ok(Self::new(program, debug))
    }

    // pub fn from_ops(ops: Vec<Operation>, debug: bool) -> Self {
    //     let program = Program::from_ops(ops);
    //     Self::new(program, debug)
    // }

    pub fn run(&mut self) {
        while let Some(op) = self.next() {
            // let start = Instant::now();
            let res = op.call(self);
            match res {
                Response::Exit(code) => self.exit(Some(code)),
                Response::Error(err) => {
                    println!("\nruntime failure:\n{}", self.error(err));
                    self.exit(Some(1));
                }
                Response::Ok => continue,
                Response::BlockReturn => {
                    let ret = self.call_stack.last_unchecked().return_address;
                    self.goto(ret)
                }
                Response::ExternReturn(obj) => {
                    obj.map(|o| self.obj_stack.push(o));
                    let ret = self.call_stack.pop().unwrap().return_address;
                    self.goto(ret);
                }
                Response::IterationDone => continue,
                Response::FunctionReturn(obj) => {
                    obj.map(|o| self.obj_stack.push(o));
                    let ret = self.call_stack.pop().unwrap().return_address;
                    self.goto(ret);
                }
                Response::BinOpReturn(obj) => {
                    obj.map(|o| self.obj_stack.push(o));
                }
            }
        }
    }

    pub fn exit(&mut self, code: Option<i32>) {
        self.counter = 0;
        self.obj_stack = Stack::new();
        self.call_stack = Stack::new();
        std::process::exit(code.unwrap_or_default());
    }

    #[inline]
    pub fn next(&mut self) -> Option<Instruction> {
        let block = self.program.get_block(self.current_block);
        let op = block.0.get(self.counter);
        self.counter += 1;
        return op.map(|x| x.operation);
    }

    #[inline]
    pub fn goto(&mut self, address: (usize, usize)) {
        // println!("{:?} -> {:?}", (self.current_block, self.counter), address);
        let base = self.call_stack.last_unchecked().base;
        self.current_block = address.0;
        self.counter = address.1;
        let new_size = base + self.program.get_block(self.current_block).1;
        if self.locals.len() < (new_size) {
            self.locals.resize(new_size, Object::new_nil());
        }
    }

    pub fn error(&mut self, e: ProgramErrorKind) -> ProgramError {
        match e {
            ProgramErrorKind::VariableExists(_) => {
                match self.call_stack.last().cloned() {
                    Ok(_frame) => todo!(),
                    // println!(
                    //     "frame type: {:?}, current variables: {:?}",
                    //     (frame.kind),
                    //     (*frame.locals)
                    //         .borrow()
                    //         .iter()
                    //         .collect::<Vec<&'static &Object>>()
                    // ),
                    Err(_) => todo!(),
                };
            }
            ProgramErrorKind::StackError(e) => {
                // println!(
                //     "call stack: {:?}",
                //     self.call_stack
                //         .last_n(10)
                //         .iter()
                //         .map(|x| format!("{:?}", x))
                //         .collect::<Vec<String>>()
                // );
                // println!(
                //     "object stack: {:?}",
                //     self.obj_stack
                //         .last_n(10)
                //         .iter()
                //         .map(|x| format!("{:?}", x))
                //         .collect::<Vec<String>>()
                // );
                todo!("{e}")
            }
            _ => {}
        };

        let block = self.program.get_block(self.current_block);
        let prev = block.0.get(self.counter - 1).unwrap();
        ProgramError(e, prev.span)
    }

    pub fn get_global(&self, idx: usize) -> &Object {
        unsafe { self.locals.get_unchecked(idx) }
    }

    pub fn get_local(&self, idx: usize) -> &Object {
        let frame = self.call_stack.last_unchecked();
        let i = frame.base + idx;
        unsafe { self.locals.get_unchecked(i) }
    }

    pub fn set_local(&mut self, idx: usize, obj: Object) {
        self.locals[self.call_stack.last_unchecked().base + idx] = obj;
    }

    pub fn push_local(&mut self, obj: Object) -> usize {
        self.locals.push(obj);
        self.locals.len() - 1
    }

    #[inline(never)]
    pub fn create_list(&mut self) -> *mut List<Object> {
        let list = List::new();
        let layout = Layout::for_value(&list);
        let alloced = self.heap.alloc_raw(layout) as *mut List<Object>;
        unsafe { alloced.copy_from_nonoverlapping(&list, 1) };
        drop(list);
        return alloced;
    }
    #[inline(never)]
    pub fn create_map(&mut self) -> *mut HashMap<&'static [u8], Object> {
        let map = HashMap::new();
        let layout = Layout::for_value(&map);
        let alloced = self.heap.alloc_raw(layout) as *mut HashMap<&'static [u8], Object>;
        unsafe { alloced.copy_from_nonoverlapping(&map, 1) };
        drop(map);
        return alloced;
    }

    pub fn heaped_iter(&mut self, list: *mut List<Object>) -> *mut ListIter<Object> {
        let iter = unsafe { list.as_ref().unwrap() }.iter();
        let layout = Layout::for_value(&iter);
        let alloced = self.heap.alloc_raw(layout) as *mut ListIter<Object>;

        unsafe { alloced.copy_from_nonoverlapping(&iter, 1) };
        return alloced;
    }
}
