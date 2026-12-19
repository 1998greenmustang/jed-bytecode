use std::{
    collections::{BTreeMap, HashMap},
    fs::File,
    io::{self},
    mem::ManuallyDrop,
};

use jed_macros::match_ops;

use crate::{
    error::{
        ProgramErrorKind::{ParsingError, TodoError},
        Result,
    },
    memory::{Dropless, list::List, peekableiterator::PeekableIterator},
    modules::{
        self,
        jed::{BinOpKind, UnOpKind},
    },
    object::Object,
    operation::{self, Block, Instruction, Operation},
    span::Span,
    utils,
};

pub struct Program {
    pub string_arena: Dropless,
    pub saved_strings: BTreeMap<String, &'static [u8]>,
    pub instructions: ManuallyDrop<List<Operation>>,
    pub funcs: BTreeMap<&'static [u8], Operation>,
    pub constructors: BTreeMap<&'static [u8], Instruction>,
    pub consts: Vec<Object>,
    pub blocks: List<Block>,
}

impl Program {
    pub fn new() -> Program {
        let mut program = Program {
            string_arena: Default::default(),
            saved_strings: BTreeMap::new(),
            instructions: Default::default(),
            funcs: BTreeMap::new(),
            constructors: BTreeMap::new(),
            blocks: List::new(),
            consts: vec![],
        };
        // register keywords/stuff that not be added later
        // probably should be a macro but (:
        program.register("main".to_owned());
        for func in modules::jed::FUNCTIONS {
            let Instruction::ExternFunc(name, _, _) = func else {
                unreachable!()
            };
            let name: &'static [u8] = program.register_bytes(name);
            program.funcs.insert(name, func.clone().into());
        }
        return program;
    }

    pub fn get_op(&self, idx: usize) -> &Operation {
        match self.instructions.get(idx) {
            Some(op) => &op,
            None => &Operation {
                operation: Instruction::Exit,
                span: Span {
                    start: 0,
                    end: 0,
                    input: "",
                },
            },
        }
    }

    pub fn register_bytes(&mut self, byte_str: &[u8]) -> &'static [u8] {
        let string = utils::display_bytes(byte_str);
        if let Some(saved) = self.saved_strings.get(&string) {
            return saved;
        } else {
            let byte_str: &[u8] = self.string_arena.alloc_slice(byte_str);
            let byte_str: &'static [u8] = unsafe { &*(byte_str as *const [u8]) };
            self.saved_strings.insert(string, byte_str);
            return byte_str;
        }
    }

    pub fn register(&mut self, string: String) -> &'static [u8] {
        if let Some(saved) = self.saved_strings.get(&string) {
            return saved;
        } else {
            let byte_str = string.as_bytes();
            let byte_str: &[u8] = self.string_arena.alloc_slice(byte_str);
            let byte_str: &'static [u8] = unsafe { &*(byte_str as *const [u8]) };
            self.saved_strings.insert(string, byte_str);
            return byte_str;
        }
    }

    pub fn register_str(&mut self, string: &str) -> &'static str {
        if string == "" {
            return "";
        };
        let byte_str = string.as_bytes();
        let byte_str: &[u8] = self.string_arena.alloc_slice(byte_str);
        let byte_str: &'static [u8] = unsafe { &*(byte_str as *const [u8]) };
        let byte_str: &'static str = unsafe { str::from_utf8_unchecked(byte_str) };
        return byte_str;
    }

    pub fn from_stuff(consts: &[String], blocks: &[Vec<Operation>]) -> Self {
        let mut this = Self::new();
        for c in consts {
            let bytes = this.register((c).into());
            let _ = this.parse_lit(bytes);
        }
        for b in blocks {
            let mut b = b.clone();
            let nlocals = b
                .iter_mut()
                .map(|x| {
                    // might as get some saving going here
                    x.span.input = this.register_str(x.span.input);

                    // ok back to calc (short for calculation)
                    if let Instruction::PushLocal(n) | Instruction::StoreLocal(n) = x.operation {
                        n + 1
                    } else {
                        0usize
                    }
                })
                .max()
                .unwrap();
            this.blocks
                .push((ManuallyDrop::new(b.iter().map(|x| *x).collect()), nlocals))
        }
        this
    }

    // pub fn register_arguments(&mut self, objects: &[Object]) -> &'static [Object] {
    //     let saved_bytes = self.string_arena.alloc_slice(objects);
    //     let saved_bytes: &'static [Object] = unsafe { &*(saved_bytes as *const [Object]) };
    //     saved_bytes
    // }

    pub fn to_file(&self, _file: &mut File) -> io::Result<()> {
        todo!()
    }

    /// TODO
    /// Bytecode files look like
    /// [
    ///  jed_magicnumber ("jed"),
    ///  Operation as u8,
    ///    if operation has `&'static [u8]` as arg: `usize` then n amount of bytes
    ///    if operation has `Option<usize>`: `true` | `false` then `usize`
    ///    if operation has `BinOpKind`: BinOpKind-able `u8`
    ///    if operation has `BuiltIn`: BuiltIn-able `u8`
    ///    else: nothing,
    ///  ...
    /// ]
    /// Spans will be added later for error reporting
    pub fn from_file(_file: &mut File) -> io::Result<Self> {
        todo!()
    }

    pub fn get_block(&self, idx: usize) -> &Block {
        unsafe { self.blocks.get_unchecked(idx) }
    }

    fn parse_token(text: &mut PeekableIterator<char>) -> Option<String> {
        let _ = text.until(|c| !&[' ', '\t', '\n', ','].contains(c));
        let c = text.peek();
        match c {
            Some(c) if c == &'"' => {
                text.next();
                if let Some(u) = text.until_any_inclusive(&['"']) {
                    let mut u: Vec<char> = u.iter().map(|e| *e).collect();
                    u.insert(0, '"');
                    return Some(u.iter().collect());
                } else {
                    // TODO parsing error
                    panic!()
                }
            }
            Some(c) if ['{', '}', ','].contains(&c) => {
                let c = text.next()?;
                return Some(c.to_string());
            }
            Some(_) => {
                if let Some(u) = text.until_any(&[' ', '\t', '{', '}', '\n', ',']) {
                    return Some(u.iter().collect());
                } else {
                    return None;
                }
            }
            None => return None,
        }
    }

    fn parse_consts(&mut self, text: &mut PeekableIterator<char>) -> Instruction {
        // im in the block here
        while let Some(literal) = Self::parse_token(text) {
            if literal == "," {
                continue;
            }
            if literal == "}" {
                break;
            }
            let literal = self.register(literal);
            let _ = self.parse_lit(literal); // TODO handle error
        }
        return Instruction::Consts;
    }

    fn parse_block(&mut self, text: &mut PeekableIterator<char>) -> Block {
        let mut block: Vec<Instruction> = Vec::new();

        while let Some(token) = Self::parse_token(text) {
            if token == "}" {
                break;
            }
            let op = token.as_str();
            // println!("{op}");
            block.push(match_ops!(
                // no argument
                {[
                    Empty,
                    Pop,
                    Dupe,
                    Swap,
                    Return,
                    Exit,
                    PushTemp,
                    PushNil,
                    StoreTemp,
                    ListPush,
                    Subscript,
                    PushRange,
                    GetPtr,
                    ReadPtr,
                    SetPtr,
                    CreateIter,
                    IterNext,
                    IterPrev,
                    IterSkip,
                    IterCurrent,
                    Debug
                ]},
                {UnaryOp, match Self::parse_token(text).unwrap().as_str() {
                    "!" => UnOpKind::Not,
                    "~" => UnOpKind::BitwiseNot,
                    "..." => UnOpKind::Spread,
                    _ => panic!(),
                }}
                {BinaryOp, match Self::parse_token(text).unwrap().as_str() {
                    "+" => BinOpKind::Add ,
                    "-" => BinOpKind::Sub ,
                    "*" => BinOpKind::Mul ,
                    "/" => BinOpKind::Div ,
                    "%" => BinOpKind::Mod ,
                    "**" => BinOpKind::Power ,
                    "root" => BinOpKind::Root ,
                    "=" => BinOpKind::Eq ,
                    "<=" => BinOpKind::LessEq ,
                    ">=" => BinOpKind::GreatEq ,
                    "<" => BinOpKind::Lesser ,
                    ">" => BinOpKind::Greater ,
                    "&&" => BinOpKind::And ,
                    "||" => BinOpKind::Or ,
                    "&" => BinOpKind::BitAnd ,
                    "|" => BinOpKind::BitOr ,
                    "^" => BinOpKind::Xor ,
                    "<<" => BinOpKind::BitShLeft ,
                    ">>" => BinOpKind::BitShRight ,
                    _ => panic!(),
                }}
                // bytes
                {[Import, SetAttribute, GetAttribute, CreateObject, PushExtern],
                    self.register(Self::parse_token(text).unwrap().into())},
                {[PushConst, PushLocal, PushGlobal, StoreLocal, ReturnIf],
                    utils::string_to_t(match Self::parse_token(text) {
                        Some(v) if utils::is_numeric(&v) => v,
                        _ => {
                            text.undo();
                            "".to_string()
                        }
                    }).expect("") // TODO handle parser error :D
                    },
                // option<usize>
                {[CreateList, ListAlloc, ListSet, ListGet],
                    utils::string_to_t(match Self::parse_token(text) {
                        Some(v) if utils::is_numeric(&v) => v,
                        _ => {
                            text.undo();
                            "".to_string()
                        }
                    }).ok()},
                // usize, option<usize>
                {PushManyConst, {
                    let lit: usize = utils::string_to_t(match Self::parse_token(text) {
                        Some(v) if utils::is_numeric(&v)  => v,
                        _ => {
                            text.undo();
                            "".to_string()
                        }
                    }).expect(""); // TODO handle parser error :D
                    let us: Option<usize> = utils::string_to_t(match Self::parse_token(text) {
                        Some(v) if utils::is_numeric(&v) => v,
                        _ => {
                            text.undo();
                            "".to_string()
                        }
                    }).ok();
                    Instruction::PushManyConst(lit, us)
                }},
                {[Call, DuplicateManyTimes],
                    if let Some(token) = Self::parse_token(text) {
                        token.parse::<usize>().ok().or({
                            text.undo();
                            None
                        })
                    } else {
                        None
                    }
                }
                {Func, {
                    let saved_name = self.register(Self::parse_token(text).unwrap());
                    let arity = Self::parse_token(text).unwrap()
                        .parse::<usize>()
                        .expect("arity is not a number or something");
                    let idx = self.instructions.len();
                    match Self::parse_token(text) {
                        Some(bracket) if bracket == "{" => {
                            let b = self.parse_block(text);
                            let op = Instruction::Func(saved_name, arity, self.blocks.len());
                            self.blocks.push(b);
                            self.funcs.insert(saved_name, op.clone().into());
                            op
                        }
                        _ => panic!("start blocks with {{ plz")
                    }
                }},
                {Object, {
                    let saved_name = self.register(Self::parse_token(text).unwrap());
                    let arity = Self::parse_token(text).unwrap()
                        .parse::<usize>()
                        .expect("arity is not a number or something");
                    let idx = self.instructions.len();
                    match Self::parse_token(text) {
                        Some(bracket) if bracket == "{" => {
                            let b = self.parse_block(text);
                            let op = Instruction::Object(saved_name, arity, self.blocks.len());
                            self.blocks.push(b);
                            self.constructors.insert(saved_name, op.clone().into());
                            op
                        }
                        _ => panic!("start blocks with {{ plz")
                    }
                }}
                {DoForIn, {
                    let arg: usize = utils::string_to_t(match Self::parse_token(text) {
                        Some(v) if v.chars().all(|c| c.is_numeric()) => v,
                        _ => {
                            text.undo();
                            "".to_string()
                        }
                    }).expect(""); // TODO handle parser error :D
                    match Self::parse_token(text) {
                        Some(bracket) if bracket == "{" => {
                            let b = self.parse_block(text);
                            let op = Instruction::DoForIn(arg, self.blocks.len());
                            self.blocks.push(b);
                            op
                        }
                        _ => panic!("start blocks with {{ plz")
                    }
                }},
                {[RangeLoop, Iterate, DoIf, DoFor,]
                    match Self::parse_token(text) {
                        Some(bracket) if bracket == "{" => {
                            let b = self.parse_block(text);
                            self.blocks.push(b);
                            self.blocks.len() - 1
                        }
                        _ => panic!("start blocks with {{ plz")
                    }
                },
                {Consts, {
                    match Self::parse_token(text) {
                        Some(bracket) if bracket == "{" => {
                            self.parse_consts(text)
                        }
                        _ => panic!("start blocks with {{ plz")
                    }
                }}
            ));
            // buffer.push(c);
        }
        let nlocals = block
            .iter()
            .map(|x| {
                if let Instruction::PushLocal(n) | Instruction::StoreLocal(n) = x {
                    *n
                } else {
                    0usize
                }
            })
            .max()
            .unwrap();
        let block: Block = (
            ManuallyDrop::new(block.iter().map(|x| Into::<Operation>::into(*x)).collect()),
            nlocals,
        );
        return block;
    }

    fn remove_comments(text: String) -> String {
        let mut new_text = text.clone();
        while let Some(o) = new_text.find('#') {
            new_text.replace_range(o..o + new_text[o..].find('\n').unwrap(), "");
        }
        return new_text;
    }

    pub fn from_string(text: String) -> Self {
        let text = Self::remove_comments(text);
        let iter = text.chars().into_iter();
        let mut program = Self::new();
        // reserve block 0
        program.blocks.push(Default::default());
        let block = program.parse_block(&mut iter.collect());
        program.blocks.replace(0, block);
        program
    }

    pub fn parse_lit(&mut self, bytes: &'static [u8]) -> Result<()> {
        let string = unsafe { String::from_utf8_unchecked(bytes.to_vec()) };
        if string.starts_with('[') && string.ends_with(']') {
            // let bytess = &string[1..string.len() - 1];
            todo!("pushing many at a time")
        } else if string.starts_with('"') && string.ends_with('"') {
            let s = &string[1..string.len() - 1];
            let sb = self.register(s.to_owned());
            self.consts.push(sb.into());
            Ok(())
        } else if string == "true" {
            self.consts.push(true.into());
            Ok(())
        } else if string == "false" {
            self.consts.push(false.into());
            Ok(())
        } else if string == "Nil" {
            self.consts.push(Object::new_nil());
            Ok(())
        } else if string.chars().all(|c| c.is_numeric()) {
            let num: i64 = match utils::string_to_t(string) {
                Ok(v) => v,
                Err(e) => return Err(e),
            };
            self.consts.push(num.into());
            Ok(())
        } else if utils::string_is_float_like(string.clone()) {
            let num: f64 = str::parse(&string).unwrap();
            self.consts.push(num.into());
            Ok(())
        } else {
            return Err(ParsingError(utils::display_bytes(bytes)));
        }
    }

    pub fn get_const(&self, idx: usize) -> Result<Object> {
        self.consts.get(idx).ok_or(TodoError).cloned()
    }

    // pub fn get_done(&self, pc: &usize) -> Result<&usize, ProgramErrorKind> {
    //     match self.block_returns.get(pc) {
    //         Some(address) => Ok(address),
    //         None => Err(ProgramErrorKind::DoneAddress),
    //     }
    // }
}
