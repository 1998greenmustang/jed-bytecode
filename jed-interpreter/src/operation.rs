use std::{convert::TryInto, fmt::Display};

use jed_macros::{
    IndexFroms, IndexToSnakeCase, SnakeCaseDisplay, SnakeCaseExists, SnakeCaseToIndex,
};

use crate::{
    error::ProgramErrorKind::{self, TodoError, TypeError},
    memory::list::List,
    modules::{
        MODULES,
        jed::{self, BinOpKind, UnOpKind},
    },
    object::{Object, ObjectKind},
    span::Span,
    utils::{display_bytes, display_option_usize},
    vm::VM,
};

// Operations, nlocals
pub type Block = (List<Operation>, usize);
type BlockIdentifer = usize;
type Arity = usize;
type Index = usize;

#[derive(Clone, Copy, Debug)]
pub struct Operation {
    pub operation: Instruction,
    pub span: Span,
}

impl From<Instruction> for Operation {
    fn from(value: Instruction) -> Self {
        Self {
            operation: value,
            span: Span::new(),
        }
    }
}

impl Operation {
    pub fn call(&self, vm: &mut VM) -> Response {
        self.operation.call(vm)
    }
}

#[repr(u8)]
#[derive(
    Clone, Copy, Debug, SnakeCaseDisplay, SnakeCaseToIndex, IndexToSnakeCase, SnakeCaseExists,
)]
pub enum Instruction {
    #[jed(type: Option<usize>, func: display_option_usize)]
    #[jed(type: &'static [u8], func: display_bytes)]
    #[jed(type: fn(&[Object]) -> Response, func: (|_| "external function"))]
    #[jed(type: Block, func: (|b: &Block| format!("{}", *b.0)))]
    Call(Option<usize>),
    PushConst(usize),
    PushManyConst(usize, Option<usize>),
    DuplicateManyTimes(Option<usize>),
    PushLocal(usize),
    PushGlobal(usize),
    PushTemp,
    PushNil,
    PushExtern(&'static [u8]),
    Pop,
    Dupe,
    Swap,
    ReturnIf(usize),
    StoreLocal(usize),
    StoreTemp,
    Func(&'static [u8], Arity, BlockIdentifer),
    Exit,
    DoFor(BlockIdentifer),
    DoForIn(usize, BlockIdentifer),
    CreateList(Option<usize>),
    ListPush,
    ListGet(Option<usize>),
    ListSet(Option<usize>),
    ListAlloc(Option<usize>),
    ListFill(usize, usize),
    Subscript,
    PushRange,
    RangeLoop(BlockIdentifer),
    GetPtr,
    ReadPtr,
    SetPtr,
    CreateIter,
    IterNext,
    IterPrev,
    IterSkip,
    IterCurrent,
    Iterate(BlockIdentifer),
    DoIf(BlockIdentifer),
    Debug,
    Import(&'static [u8]),
    Empty,
    ExternFunc(&'static [u8], usize, fn(&[Object]) -> Response),
    Object(&'static [u8], usize, BlockIdentifer),
    CreateObject(&'static [u8]),
    GetAttribute(&'static [u8]),
    SetAttribute(&'static [u8]),
    Consts,
    BinaryOp(BinOpKind),
    UnaryOp(UnOpKind),
    Name,
    Return, // essentially just a label, just here for macros
}

#[derive(Debug)]
pub enum Response {
    Ok,
    BlockReturn,
    Error(ProgramErrorKind),
    Exit(i32),
    IterationDone,
    ExternReturn(Option<Object>),
    FunctionReturn(Option<Object>),
    BinOpReturn(Option<Object>),
}

impl Instruction {
    pub fn call(&self, vm: &mut VM) -> Response {
        // print!("{self}, ",);
        // println!("locals: {:?}", vm.locals);
        match self {
            // TODO obvious macro
            Instruction::Call(maybe) => self.op_call(vm, maybe),
            Instruction::PushConst(idx) => self.op_push_const(vm, idx),
            Instruction::PushLocal(idx) => self.op_push_local(vm, idx),
            Instruction::PushGlobal(idx) => self.op_push_global(vm, idx),
            Instruction::PushTemp => self.op_push_temp(vm),
            Instruction::PushExtern(name) => self.op_push_extern(vm, name),
            Instruction::Pop => self.op_pop(vm),
            Instruction::StoreLocal(idx) => self.op_store_local(vm, idx),
            Instruction::StoreTemp => self.op_store_temp(vm),
            Instruction::Func(name, arity, block) => self.op_func(vm, name, arity, block),
            Instruction::Exit => self.op_exit(vm),
            Instruction::DoFor(block) => self.op_do_for(vm, block),
            Instruction::DoForIn(idx, block) => self.op_do_for_in(vm, idx, block),
            Instruction::CreateList(maybe_n) => self.op_create_list(vm, maybe_n),
            Instruction::ListPush => self.op_list_push(vm),
            Instruction::ListGet(maybe_idx) => self.op_list_get(vm, maybe_idx),
            Instruction::ListSet(maybe_idx) => self.op_list_set(vm, maybe_idx),
            Instruction::ListAlloc(n) => self.op_list_alloc(vm, n),
            Instruction::Subscript => self.op_subscript(vm),
            Instruction::PushRange => self.op_push_range(vm),
            Instruction::GetPtr => self.op_get_ptr(vm),
            Instruction::ReadPtr => self.op_read_ptr(vm),
            Instruction::SetPtr => self.op_set_ptr(vm),
            Instruction::CreateIter => self.op_create_iter(vm),
            Instruction::IterCurrent => self.op_iter_current(vm),
            Instruction::Iterate(block) => self.op_iterate(vm, block),
            Instruction::DoIf(block) => self.op_do_if(vm, block),
            Instruction::Debug => self.op_debug(vm),
            Instruction::Import(name) => self.op_import(vm, name),
            Instruction::Dupe => self.op_dupe(vm),
            Instruction::Swap => self.op_swap(vm),
            Instruction::ReturnIf(idx) => self.op_return_if(vm, idx),
            Instruction::Return => self.op_return(vm),
            Instruction::ListFill(_, _) => self.op_list_fill(vm),
            Instruction::RangeLoop(block) => self.op_range_loop(vm, block),
            Instruction::PushManyConst(cnst, maybe_n) => self.op_push_many_const(vm, cnst, maybe_n),
            Instruction::Object(name, arity, block) => self.op_object(vm, name, arity, block),
            Instruction::CreateObject(name) => self.op_create_object(vm, name),
            Instruction::SetAttribute(attr) => self.op_set_attribute(vm, attr),
            Instruction::GetAttribute(attr) => self.op_get_attribute(vm, attr),
            Instruction::Consts => Response::Ok,
            Instruction::Name => Response::Ok,
            Instruction::BinaryOp(kind) => self.op_bin_op(vm, kind),
            Instruction::UnaryOp(kind) => self.op_un_op(vm, kind),
            Instruction::DuplicateManyTimes(maybe_n) => self.op_duplicate_many_times(vm, maybe_n),
            Instruction::PushNil => self.op_push_nil(vm),
            _ => todo!("{}", self),
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_call(&self, vm: &mut VM, maybe: &Option<usize>) -> Response {
        match maybe {
            Some(func) => vm.call(*func),
            None => {
                let obj = match vm.obj_stack.pop() {
                    Ok(o) => o,
                    Err(e) => return Response::Error(e),
                };
                if obj.is(ObjectKind::Instruction) {
                    vm.call_op(obj.instruction())
                } else if obj.is(ObjectKind::Operation) {
                    vm.call_op(obj.operation().operation)
                } else {
                    return Response::Error(ProgramErrorKind::TypeError(
                        ObjectKind::Func,
                        obj.kind,
                    ));
                }
            }
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_push_const(&self, vm: &mut VM, idx: &usize) -> Response {
        let obj = unsafe { vm.program.consts.get_unchecked(*idx) };
        vm.obj_stack.push(*obj);
        Response::Ok
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_push_nil(&self, vm: &mut VM) -> Response {
        vm.obj_stack.push(Object::new_nil());
        Response::Ok
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_push_local(&self, vm: &mut VM, idx: &usize) -> Response {
        let obj = vm.get_local(*idx);
        vm.obj_stack.push(*obj);
        Response::Ok
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_push_global(&self, vm: &mut VM, idx: &usize) -> Response {
        let obj = vm.get_global(*idx);
        vm.obj_stack.push(obj.clone());
        Response::Ok
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_push_temp(&self, vm: &mut VM) -> Response {
        if let Some(tmp) = vm.temp {
            vm.obj_stack.push(tmp);
            return Response::Ok;
        } else {
            return Response::Error(ProgramErrorKind::TempPush);
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_push_extern(&self, vm: &mut VM, name: &[u8]) -> Response {
        if let Some(op) = vm.program.funcs.get(name) {
            // TODO this redoes things, add a check to ignore
            vm.obj_stack.push(Object::new_operation(op));
            Response::Ok
        } else {
            Response::Error(TodoError)
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_pop(&self, vm: &mut VM) -> Response {
        match { vm.obj_stack.pop() } {
            Ok(_) => Response::Ok,
            Err(_) => Response::Error(ProgramErrorKind::StackError(1)),
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_store_local(&self, vm: &mut VM, idx: &usize) -> Response {
        match vm.obj_stack.pop() {
            Ok(obj) => {
                vm.set_local(*idx, obj);
                return Response::Ok;
            }
            Err(e) => return Response::Error(e),
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_store_temp(&self, vm: &mut VM) -> Response {
        match { vm.obj_stack.pop() } {
            Ok(obj) => {
                vm.temp = Some(obj);
                Response::Ok
            }
            Err(e) => Response::Error(e),
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_func(&self, vm: &mut VM, _name: &[u8], _arity: &usize, _block: &usize) -> Response {
        vm.push_local(self.into());
        Response::Ok
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_exit(&self, _vm: &mut VM) -> Response {
        // TODO accept exit code here
        Response::Exit(0)
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_do_for(&self, vm: &mut VM, block: &usize) -> Response {
        match { vm.obj_stack.pop() } {
            Ok(obj) => {
                if obj.is(ObjectKind::Integer) {
                    let times = obj.integer();
                    let old = (vm.current_block, vm.counter);
                    vm.current_block = *block;
                    vm.counter = 0;
                    for _ in 0..times {
                        vm.run()
                    }
                    vm.current_block = old.0;
                    vm.counter = old.1;
                }
                Response::Ok
            }
            Err(e) => Response::Error(e),
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_do_for_in(&self, vm: &mut VM, idx: &usize, block: &usize) -> Response {
        let obj = vm.get_local(*idx).clone();
        if obj.is(ObjectKind::List) {
            unsafe {
                let old = (vm.current_block, vm.counter);
                vm.goto((*block, 0));
                for _ in 0..(*obj.list()).len() {
                    vm.run();
                }
                vm.current_block = old.0;
                vm.counter = old.1;
                vm.goto(old);
            }
        } else if obj.is(ObjectKind::Iterator) {
            let old = (vm.current_block, vm.counter);
            vm.goto((*block, 0));
            while let Some(_obj) = (unsafe { *obj.iterator() }).next() {
                // vm.counter = pc;
                vm.run();
            }
            vm.current_block = old.0;
            vm.counter = old.1;
        } else {
            return Response::Error(ProgramErrorKind::TypeError(ObjectKind::List, obj.kind));
        }
        let _ = vm.call_stack.pop();
        return Response::Ok;
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_create_list(&self, vm: &mut VM, maybe_n: &Option<usize>) -> Response {
        // create an empty list

        let num = match *maybe_n {
            Some(v) => v,
            None => vm.obj_stack.len(),
        };
        let list = vm.create_list();
        let pop_res = vm.obj_stack.pop_n(num);
        match pop_res {
            Ok(objs) => {
                let deref_list = unsafe { list.as_mut().unwrap() };
                for o in objs {
                    deref_list.push(*o);
                }
            }
            Err(e) => return Response::Error(e),
        };
        let obj = Object::new_list(list);
        vm.obj_stack.push(obj);

        Response::Ok
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_list_push(&self, vm: &mut VM) -> Response {
        unsafe {
            match vm.obj_stack.pop() {
                Ok(new_item) => match { vm.obj_stack.pop_mut() } {
                    Ok(obj) => {
                        if obj.is(ObjectKind::List) {
                            (*obj.list()).push(new_item);
                            return Response::Ok;
                        } else {
                            return Response::Error(ProgramErrorKind::TypeError(
                                ObjectKind::List,
                                obj.kind,
                            ));
                        }
                    }
                    Err(_) => Response::Error(ProgramErrorKind::StackError(1)),
                },
                Err(_) => Response::Error(ProgramErrorKind::StackError(1)),
            }
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_list_get(&self, vm: &mut VM, maybe_idx: &Option<usize>) -> Response {
        let idx = match maybe_idx {
            Some(v) => *v,
            None => {
                let obj = vm.obj_stack.pop();
                match obj {
                    Ok(v) if v.is_usizeable() => v.usize(),
                    Ok(v) => {
                        return Response::Error(ProgramErrorKind::TypeError(
                            ObjectKind::Integer,
                            v.kind,
                        ));
                    }
                    Err(e) => return Response::Error(e),
                }
            }
        };
        match { vm.obj_stack.pop() } {
            Ok(object) if object.is(ObjectKind::List) => unsafe {
                if let Some(obj) = (*object.list()).get(idx) {
                    vm.obj_stack.push(*obj);
                    Response::Ok
                } else {
                    Response::Error(ProgramErrorKind::ListIndexError(
                        idx,
                        (*object.data.list).len(),
                    ))
                }
            },
            Ok(object) => {
                Response::Error(ProgramErrorKind::TypeError(ObjectKind::List, object.kind))
            }
            Err(e) => Response::Error(e),
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_list_set(&self, vm: &mut VM, maybe_idx: &Option<usize>) -> Response {
        unsafe {
            let idx = match maybe_idx {
                Some(v) => *v,
                None => {
                    let obj = vm.obj_stack.pop();
                    match obj {
                        Ok(obj) if obj.is_usizeable() => obj.usize(),
                        Ok(obj) => {
                            return Response::Error(ProgramErrorKind::TypeError(
                                ObjectKind::Integer,
                                obj.kind,
                            ));
                        }

                        Err(e) => return Response::Error(e),
                    }
                }
            };
            match { vm.obj_stack.pop_n(2) } {
                Ok(objects) => {
                    let list = &objects[1];
                    let obj = &objects[0];

                    if list.is(ObjectKind::List) {
                        let list = &mut (*list.list());
                        if idx < list.len() {
                            list.replace(idx, *obj);
                            Response::Ok
                        } else {
                            Response::Error(ProgramErrorKind::ListIndexError(idx, list.len()))
                        }
                    } else {
                        Response::Error(ProgramErrorKind::TypeError(ObjectKind::List, list.kind))
                    }
                }
                Err(e) => Response::Error(e),
            }
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_list_alloc(&self, vm: &mut VM, maybe_n: &Option<usize>) -> Response {
        unsafe {
            let num = match maybe_n {
                Some(v) => *v,
                None => {
                    let obj = vm.obj_stack.pop();
                    match obj {
                        Ok(v) if v.is_usizeable() => v.usize(),
                        Ok(v) => {
                            return Response::Error(ProgramErrorKind::TypeError(
                                ObjectKind::Integer,
                                v.kind,
                            ));
                        }
                        Err(e) => return Response::Error(e),
                    }
                }
            };
            match { vm.obj_stack.pop_mut() } {
                Ok(&mut Object { kind, data }) => {
                    if kind == ObjectKind::List
                        && let list = data.list
                    {
                        (*list).alloc(num);
                        Response::Ok
                    } else {
                        Response::Error(ProgramErrorKind::TypeError(ObjectKind::List, kind))
                    }
                }
                Err(_) => Response::Error(ProgramErrorKind::StackError(1)),
            }
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_subscript(&self, vm: &mut VM) -> Response {
        unsafe {
            let Ok([list, start, end, by]) = vm.obj_stack.pop_n(4) else {
                return Response::Error(TodoError);
            };
            let list = list.clone();
            let end = if end.is(ObjectKind::Nil) {
                (*list.list()).len()
            } else if end.is_usizeable() {
                end.usize()
            } else {
                return Response::Error(TodoError);
            };
            let by = if by.is(ObjectKind::Nil) {
                1
            } else if by.is_usizeable() {
                by.usize()
            } else {
                return Response::Error(TodoError);
            };

            for i in (start.usize()..end).step_by(by) {
                if let Some(obj) = (*(list.clone()).list()).get(i) {
                    vm.obj_stack.push(obj.clone());
                } else {
                    return Response::Error(ProgramErrorKind::OutOfBounds);
                }
            }
            Response::Ok
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_push_range(&self, vm: &mut VM) -> Response {
        let (steps, end, start) = match { vm.obj_stack.pop_n(3) } {
            Ok(xs) => (&xs[2], &xs[1], &xs[0]),
            Err(e) => return Response::Error(e),
        };
        let steps = if steps.is_usizeable() {
            steps.usize()
        } else {
            return Response::Error(TodoError);
        };
        match (start.kind, end.kind) {
            (ObjectKind::Integer, ObjectKind::Integer) => {
                for v in (start.integer()..end.integer()).step_by(steps) {
                    vm.obj_stack.push(v.into());
                }

                return Response::Ok;
            }
            (ObjectKind::UnsignedInt, ObjectKind::UnsignedInt) => {
                for v in (start.unsigned()..end.unsigned()).step_by(steps) {
                    vm.obj_stack.push(v.into());
                }

                return Response::Ok;
            }
            _ => todo!(),
        };
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_get_ptr(&self, _vm: &mut VM) -> Response {
        match self {
            //     Operation::GetPtr => match { vm.obj_stack.pop() } {
            //         Ok(obj) => {
            //             let ptr_obj = Object::new(ObjectData::Pointer(&mut &*obj as *mut &Object));
            //             let ptr_obj: RegObject = vm.register_single(ptr_obj);
            //             vm.obj_stack.push(ptr_obj);
            //             Response::Ok
            //         }
            //         Err(_) => Response::Error(ProgramErrorKind::StackError(1)),
            //     },
            _ => todo!("pointer ops"),
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_read_ptr(&self, _vm: &mut VM) -> Response {
        match self {
            // Operation::ReadPtr => match { vm.obj_stack.pop() } {
            //     Ok(ptr_obj) => {
            //         if let ObjectData::Pointer(real_ptr) = ptr_obj.data {
            //             let val: RegObject = unsafe { real_ptr.read() };
            //             vm.obj_stack.push(val);
            //             Response::Ok
            //         } else {
            //             Response::Error(ProgramErrorKind::TypeError(
            //                 ObjectKind::Pointer,
            //                 ptr_obj.kind,
            //             ))
            //         }
            //     }
            //     Err(_) => Response::Error(ProgramErrorKind::StackError(1)),
            // },
            _ => todo!("pointer ops"),
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_set_ptr(&self, _vm: &mut VM) -> Response {
        match self {
            // Operation::SetPtr => unsafe {
            // match { vm.obj_stack.pop_n(2) } {
            //     Ok(objects) => {
            //         let obj = objects.get_unchecked(0);
            //         let ptr_obj = objects.get_unchecked(1);

            //         if let ObjectData::Pointer(real_ptr) = ptr_obj.data {
            //             real_ptr.copy_from(obj, 1);
            //             Response::Ok
            //         } else {
            //             Response::Error(ProgramErrorKind::TypeError(
            //                 ObjectKind::Pointer,
            //                 ptr_obj.kind,
            //             ))
            //         }
            //     }
            //     Err(_) => Response::Error(ProgramErrorKind::StackError(2)),
            // }
            // },
            _ => todo!("pointer ops"),
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_create_iter(&self, vm: &mut VM) -> Response {
        match { vm.obj_stack.pop() } {
            Ok(list_obj) if list_obj.is(ObjectKind::List) => {
                let ls = list_obj.list();
                let iter = vm.heaped_iter(ls);
                let iter_obj = Object::new_iterator(iter);
                vm.obj_stack.push(iter_obj);
                Response::Ok
            }
            Ok(obj) => Response::Error(ProgramErrorKind::TypeError(ObjectKind::List, obj.kind)),
            Err(_) => Response::Error(ProgramErrorKind::StackError(1)),
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_iter_current(&self, vm: &mut VM) -> Response {
        let data = vm.call_stack.last_unchecked().last_internal();
        // let locals = vm.call_stack.last().unwrap().locals.borrow().iter();
        match data.kind {
            _ if data.is(ObjectKind::Iterator) => {
                let obj = Object::new_unsigned(
                    (unsafe { (*data.iterator()).clone() }.current - 1)
                        .try_into()
                        .unwrap(),
                );
                vm.obj_stack.push(obj);

                Response::Ok
            }
            _ => Response::Error(TypeError(ObjectKind::Iterator, data.kind)),
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_iterate(&self, vm: &mut VM, block: &usize) -> Response {
        match { vm.obj_stack.pop_mut().cloned() } {
            Ok(object) if object.is(ObjectKind::Iterator) => {
                let iter = unsafe { object.iterator().as_mut_unchecked() };
                vm.call_stack.last_mut_unchecked().push_internal(object);
                let old = (vm.current_block, vm.counter);
                while let Some(obj) = iter.next() {
                    vm.goto((*block, 0));
                    vm.obj_stack.push(*obj);
                    vm.run();
                }
                vm.goto(old);
                Response::IterationDone
            }
            Ok(object) => Response::Error(ProgramErrorKind::TypeError(
                ObjectKind::Iterator,
                object.kind,
            )),
            Err(_) => Response::Error(ProgramErrorKind::StackError(1)),
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_do_if(&self, vm: &mut VM, block: &usize) -> Response {
        let b = match vm.obj_stack.pop() {
            Ok(v) => v,
            Err(e) => return Response::Error(e),
        };

        if b.is(ObjectKind::Bool) {
            if b.bool() {
                vm.goto((*block, 0));
            }
            Response::Ok
        } else {
            Response::Error(ProgramErrorKind::TypeError(ObjectKind::Bool, b.kind))
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_debug(&self, _vm: &mut VM) -> Response {
        todo!("debug")
        // match self {
        //     Instruction::Debug => {
        //         // let objs = match unsafe { vm.obj_stack.at_most_n(10) } {
        //         //     Ok(os) => Ok(os),
        //         //     Err(e) => vm.error(e),
        //         // }?;
        //         // let frames = match unsafe { vm.call_stack.at_most_n(10) } {
        //         //     Ok(fs) => Ok(fs),
        //         //     Err(e) => vm.error(e),
        //         // }?;
        //         // println!("object stack: {:?}", objs);
        //         // println!("call stack: {:?}", frames);
        //         Response::Ok
        //     }
        //     _ => unreachable!(),
        // }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_import(&self, vm: &mut VM, module: &&'static [u8]) -> Response {
        if let Some(m) = MODULES.iter().find(|m| m.1 == *module) {
            // TODO save imported modules?
            for func in m.2 {
                let Instruction::ExternFunc(name, _, _) = func else {
                    unreachable!()
                };
                let name = &[module, b":" as &[u8], name].concat();
                let name: &'static [u8] = vm.program.register_bytes(name);
                vm.program.funcs.insert(name, (*func).into());
            }
            Response::Ok
        } else {
            Response::Error(ProgramErrorKind::TodoError)
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_dupe(&self, vm: &mut VM) -> Response {
        match vm.obj_stack.last() {
            Ok(o) => {
                vm.obj_stack.push(*o);
                Response::Ok
            }
            Err(e) => Response::Error(e),
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_swap(&self, vm: &mut VM) -> Response {
        if vm.obj_stack.len() > 2 {
            vm.obj_stack.swap();
            Response::Ok
        } else {
            Response::Error(ProgramErrorKind::StackError(2))
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_return_if(&self, vm: &mut VM, idx: &usize) -> Response {
        match vm.obj_stack.pop() {
            Ok(b) if b.is(ObjectKind::Bool) => {
                if b.bool() {
                    Response::FunctionReturn(Some(*vm.get_local(*idx)))
                } else {
                    Response::Ok
                }
            }
            Ok(o) => Response::Error(TypeError(ObjectKind::Bool, o.kind)),
            Err(e) => Response::Error(e),
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_return(&self, _vm: &mut VM) -> Response {
        Response::FunctionReturn(None)
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_list_fill(&self, _vm: &mut VM) -> Response {
        todo!("listfill")
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_range_loop(&self, vm: &mut VM, block: &usize) -> Response {
        let (steps, end, start) = match { vm.obj_stack.pop_n(3) } {
            Ok(xs) => (xs[2], xs[1], xs[0]),
            Err(e) => return Response::Error(e),
        };
        let steps = if steps.is_usizeable() {
            steps.usize()
        } else if steps.is(ObjectKind::Nil) {
            1
        } else {
            todo!()
        };
        match (start.kind, end.kind) {
            (ObjectKind::Integer, ObjectKind::Integer) => {
                let old = (vm.current_block, vm.counter);
                // TODO this could be somewhere cool
                for i in (start.integer()..end.integer()).step_by(steps) {
                    vm.goto((*block, 0));
                    vm.obj_stack.push(i.into());
                    vm.run();
                }
                vm.goto(old);
                return Response::IterationDone;
            }
            (ObjectKind::UnsignedInt, ObjectKind::UnsignedInt) => {
                let old = (vm.current_block, vm.counter);
                vm.current_block = *block;
                for i in (start.unsigned()..end.unsigned()).step_by(steps) {
                    vm.counter = 0;
                    vm.obj_stack.push(i.into());
                    vm.run();
                }
                vm.current_block = old.0;
                vm.counter = old.1;
                return Response::IterationDone;
            }
            _ => todo!(),
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_push_many_const(&self, vm: &mut VM, idx: &usize, maybe_n: &Option<usize>) -> Response {
        let n = match maybe_n {
            Some(n) => *n,
            None => match vm.obj_stack.pop() {
                Ok(o) if o.is_usizeable() => o.usize(),
                Ok(o) => {
                    return Response::Error(TypeError(ObjectKind::UnsignedInt, o.kind));
                }
                Err(e) => return Response::Error(e),
            },
        };
        let lit = vm.program.get_const(*idx);
        match lit {
            Ok(lit) => {
                for _ in 0..n {
                    vm.obj_stack.push(lit);
                }
                Response::Ok
            }
            Err(e) => Response::Error(e),
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_object(&self, _vm: &mut VM, _name: &[u8], _arity: &usize, _block: &usize) -> Response {
        todo!("object");
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_create_object(&self, vm: &mut VM, name: &'static [u8]) -> Response {
        vm.create_object(name)
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_set_attribute(&self, vm: &mut VM, name: &'static [u8]) -> Response {
        let object = vm.obj_stack.pop();
        match &object {
            Ok(obj) if obj.is(ObjectKind::Data) => {
                let ptr = obj.data();
                if let Ok(attr) = vm.obj_stack.pop() {
                    unsafe { ptr.as_mut_unchecked() }.insert(name, attr);
                    vm.obj_stack.push(object.unwrap());
                    Response::Ok
                } else {
                    Response::Error(ProgramErrorKind::StackError(1))
                }
            }
            Ok(_) => todo!(),
            Err(_e) => todo!(),
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_get_attribute(&self, vm: &mut VM, name: &'static [u8]) -> Response {
        let object = vm.obj_stack.pop();
        match object {
            Ok(obj) if obj.is(ObjectKind::Data) => {
                let ptr = obj.data();
                if let Some(attr) = unsafe { ptr.as_ref_unchecked() }.get(name) {
                    vm.obj_stack.push(*attr);
                    Response::Ok
                } else {
                    Response::Error(ProgramErrorKind::TodoError)
                }
            }
            Ok(_) => todo!(),
            Err(_e) => todo!(),
        }
    }

    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_un_op(&self, vm: &mut VM, kind: &UnOpKind) -> Response {
        if let UnOpKind::Spread = kind {
            let spread = jed::spread(&mut vm.obj_stack);
            return match spread {
                Response::FunctionReturn(object) => {
                    object.map(|o| vm.obj_stack.push(o));
                    Response::Ok
                }
                _ => spread,
            };
        };

        let res = match vm.obj_stack.pop_n(1) {
            Ok(objs) => match kind {
                UnOpKind::Not => jed::not(objs),
                UnOpKind::BitwiseNot => jed::bitwise_not(objs),
                _ => unreachable!(),
            },
            Err(e) => return Response::Error(e),
        };
        match res {
            Response::FunctionReturn(object) => {
                object.map(|o| vm.obj_stack.push(o));
                Response::Ok
            }
            _ => res,
        }
    }
    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_duplicate_many_times(&self, vm: &mut VM, maybe_n: &Option<usize>) -> Response {
        match (maybe_n, vm.obj_stack.pop()) {
            (Some(n), Ok(obj)) => {
                for _ in 0usize..*n {
                    vm.obj_stack.push(obj);
                }
                Response::Ok
            }
            (None, Ok(n)) if let Ok(obj) = vm.obj_stack.pop() => {
                for _ in 0usize..n.usize() {
                    vm.obj_stack.push(obj);
                }
                Response::Ok
            }
            _ => Response::Error(TodoError),
        }
    }
    #[cfg_attr(feature = "profiling", inline(never))]
    fn op_bin_op(&self, vm: &mut VM, kind: &BinOpKind) -> Response {
        match vm.obj_stack.pop_n(2) {
            Ok(objs) => {
                match kind {
                    &BinOpKind::Add => jed::add(objs),
                    &BinOpKind::Sub => jed::sub(objs),
                    &BinOpKind::Mul => jed::mul(objs),
                    &BinOpKind::Div => jed::div(objs),
                    &BinOpKind::Mod => jed::modulus(objs),
                    &BinOpKind::Power => jed::pow(objs),
                    &BinOpKind::Root => jed::root(objs),
                    &BinOpKind::Eq => jed::eq(objs),
                    &BinOpKind::LessEq => jed::lesseq(objs),
                    &BinOpKind::GreatEq => jed::greateq(objs),
                    &BinOpKind::Lesser => jed::lesser(objs),
                    &BinOpKind::Greater => jed::greater(objs),
                    &BinOpKind::And => jed::and(objs),
                    &BinOpKind::Or => jed::or(objs),
                    // BinOpKind::BitAnd => jed::bitand(objs),
                    // BinOpKind::BitOr => jed::bitor(objs),
                    // BinOpKind::Xor => jed::xor(objs),
                    // BinOpKind::BitShLeft => jed::bitshleft(objs),
                    // BinOpKind::BitShRight => jed::bitshright(objs)
                    _ => todo!("{kind}"),
                }
            }
            Err(e) => return Response::Error(e),
        }
    }
}
