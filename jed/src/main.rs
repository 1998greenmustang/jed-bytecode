#![feature(iter_next_chunk)]
use std::collections::{BTreeSet, HashMap, HashSet};
use std::env;

use jed_bytecode::memory::Dropless;
use jed_bytecode::program::Program;
use jed_bytecode::span::Span;
/// used in `parser.rs`
use pest::Parser;

use crate::parser::{JedParser, Node, NodeData, Rule, UnaryOpKind};
use jed_bytecode::operation::{Block, Instruction, Operation, Response};
use jed_bytecode::vm::VM;

mod parser;

type ConstTable = HashMap<String, usize>;
type BlockList = Vec<Vec<Operation>>;
#[derive(Clone, Copy, Debug)]
struct Symbol {
    global: bool,
    index: usize,
}
type SymbolTable = HashMap<String, Symbol>;

impl Symbol {
    pub fn store(&self) -> Instruction {
        Instruction::StoreLocal(self.index)
    }
    pub fn push(&self) -> Instruction {
        if self.global {
            Instruction::PushGlobal(self.index)
        } else {
            Instruction::PushLocal(self.index)
        }
    }
}

fn generate(
    arena: &mut Dropless,
    consts: &ConstTable,
    blocks: &mut BlockList,
    mut symbs: SymbolTable,
    node: &Node,
) -> Vec<Operation> {
    match node.data.clone() {
        NodeData::End => vec![],
        NodeData::Program(ast_nodes) => {
            for x in ast_nodes.iter().filter_map(|x| {
                if let NodeData::Assignment(id, ..) = x.data.clone() {
                    Some(id)
                } else {
                    None
                }
            }) {
                let len = symbs.len();
                symbs.entry(x.as_string()).or_insert(Symbol {
                    global: true,
                    index: len,
                });
            }
            blocks.push(vec![]);
            let prog = ast_nodes
                .iter()
                .flat_map(|x| generate(arena, consts, blocks, symbs.clone(), x))
                .collect::<Vec<_>>();
            blocks[0] = prog.clone();
            prog
        }
        NodeData::Block(ast_nodes) => {
            for x in ast_nodes.clone() {
                if let NodeData::Assignment(id, ..) = x.data
                    && let NodeData::Ident(id) = &id.data
                {
                    let len = symbs.len();

                    symbs.entry(id.into()).or_insert(Symbol {
                        global: true,
                        index: len,
                    });
                }
            }
            ast_nodes
                .iter()
                .flat_map(|x| generate(arena, consts, blocks, symbs.clone(), x))
                .collect()
        }
        NodeData::Bool(_) | NodeData::Str(_) | NodeData::Int(_) | NodeData::Float(_) => {
            vec![Operation {
                operation: Instruction::PushConst(*consts.get(&node.as_string()).unwrap()),
                span: node.span,
            }]
        }
        NodeData::Ident(ident) => {
            if let Some(sym) = symbs.get(&ident) {
                vec![Operation {
                    span: node.span,
                    operation: sym.push(),
                }]
            } else {
                todo!("handle parsing errors")
            }
        }
        NodeData::Unary(unary_op_kind, ast_node) => {
            if let NodeData::ListConstructor(ast_node, ast_node1) = &ast_node.data
                && unary_op_kind == UnaryOpKind::Spread
            {
                let mut res = generate(arena, consts, blocks, symbs.clone(), &ast_node);
                res.append(&mut generate(
                    arena,
                    consts,
                    blocks,
                    symbs.clone(),
                    &ast_node1,
                ));
                res.push(Operation {
                    operation: Instruction::DuplicateManyTimes(None),
                    span: node.span,
                });
                res
            } else {
                let mut res = generate(arena, consts, blocks, symbs.clone(), &ast_node);
                res.push(Operation {
                    operation: Instruction::UnaryOp(unary_op_kind.into()),
                    span: node.span,
                });
                res
            }
        }
        NodeData::Binary(binary_op_kind, ast_node, ast_node1) => {
            let mut res = generate(arena, consts, blocks, symbs.clone(), &ast_node);
            res.append(&mut generate(
                arena,
                consts,
                blocks,
                symbs.clone(),
                &ast_node1,
            ));
            res.push(Operation {
                operation: Instruction::BinaryOp(binary_op_kind.into()),
                span: node.span,
            });
            res
        }
        NodeData::Assignment(ident, _kind, value) => {
            if let NodeData::Function(_kind, args, block) = value.clone().data {
                let mut i = 0;
                let mut store_args = vec![];
                for x in args.clone() {
                    let num = symbs.entry(x.as_string()).or_insert_with(|| {
                        let old = i.clone();
                        i += 1;
                        Symbol {
                            global: false,
                            index: old,
                        }
                    });
                    store_args.push(Operation {
                        operation: num.store(),
                        span: x.span,
                    })
                }
                // symbs.insert(ident.as_string(), symbs.len());
                let block = generate(arena, consts, blocks, symbs, &block);
                blocks.push(
                    vec![store_args, block]
                        .iter()
                        .flat_map(|x| x.clone())
                        .collect(),
                );
                vec![Operation {
                    span: node.span,
                    operation: Instruction::Func(
                        register(arena, ident.as_string()),
                        args.len(),
                        blocks.len() - 1,
                    ),
                }]
                // generate(arena, consts, HashMap::new(), ast_node1)
            } else if let NodeData::Subscript(ident, start, _end, _steps) = ident.data {
                let mut list = generate(arena, consts, blocks, symbs.clone(), &value);
                list.push(Operation {
                    operation: symbs.get(&ident.as_string()).unwrap().push(),
                    span: ident.span,
                });
                list.append(&mut generate(arena, consts, blocks, symbs.clone(), &*start));
                list.push(Operation {
                    operation: Instruction::ListSet(None),
                    span: node.span,
                });
                list
            } else {
                let mut value = generate(arena, consts, blocks, symbs.clone(), &value);
                let len = symbs.len();
                let symbol = symbs.entry(ident.as_string()).or_insert(Symbol {
                    global: false,
                    index: len,
                });
                value.push(Operation {
                    operation: symbol.store(),
                    span: node.span,
                });
                value
            }
        }
        NodeData::Function(kind, ast_nodes, ast_node) => todo!(),
        NodeData::If(cond, then, els) => {
            let mut doif = generate(arena, consts, blocks, symbs.clone(), &cond);
            let then_idx = blocks.len();
            blocks.push(vec![]);
            let then = generate(arena, consts, blocks, symbs.clone(), &then);
            blocks[then_idx] = then;
            let else_block = els.map(|x| {
                generate(arena, consts, blocks, symbs.clone(), &x);
                blocks.len()
            });
            doif.push(Operation {
                span: node.span,
                operation: Instruction::DoIf(then_idx),
            });
            doif
        }
        NodeData::Return(ast_node) => {
            let mut value = generate(arena, consts, blocks, symbs, &ast_node);
            value.push(Operation {
                operation: Instruction::Return,
                span: node.span,
            });
            value
        }
        NodeData::Call(ast_node, ast_node1) => {
            let callee = *ast_node.clone();
            if let NodeData::Function(..) = callee.data {
                todo!()
            } else if let NodeData::Ident(id) = callee.data {
                let push_stmt = Operation {
                    operation: if id.contains('.') {
                        let id = register(arena, id.replace('.', ":"));
                        Instruction::PushExtern(id)
                    } else {
                        symbs.get(id.as_str()).unwrap().push()
                    },
                    span: callee.span,
                };
                let mut args = ast_node1
                    .iter()
                    .flat_map(|x| generate(arena, consts, blocks, symbs.clone(), x))
                    .collect::<Vec<_>>();
                args.push(push_stmt);
                args.push(Operation {
                    operation: Instruction::Call(None),
                    span: node.span,
                });
                args
            } else {
                panic!()
            }
        }
        NodeData::Include(i) => vec![Operation {
            operation: Instruction::Import(register(arena, i)),
            span: node.span,
        }],
        NodeData::ListConstructor(ast_node, ast_node1) => {
            let mut value = generate(arena, consts, blocks, symbs.clone(), &ast_node);
            value.append(&mut generate(
                arena,
                consts,
                blocks,
                symbs.clone(),
                &ast_node1,
            ));
            value.push(Operation {
                operation: Instruction::DuplicateManyTimes(None),
                span: node.span,
            });
            value.push(Operation {
                operation: Instruction::CreateList(None),
                span: node.span,
            });
            value
        }
        NodeData::ListLiteral(ast_nodes) => {
            let mut elements = ast_nodes
                .iter()
                .flat_map(|x| generate(arena, consts, blocks, symbs.clone(), x))
                .collect::<Vec<_>>();
            elements.push(Operation {
                operation: Instruction::CreateList(None),
                span: node.span,
            });
            elements
        }
        NodeData::Range(ast_node, ast_node1, ast_node2) => todo!(),
        NodeData::For(iden, thingy, block) => {
            let local = Symbol {
                global: false,
                index: symbs.len(),
            };
            symbs.insert(iden.as_string(), local);

            let block_idx = blocks.len();
            blocks.push(vec![]);
            let range_thingy = match thingy.data {
                NodeData::Range(start, end, by) => {
                    let mut start = generate(arena, consts, blocks, symbs.clone(), &*start);
                    start.append(
                        &mut end
                            .clone()
                            .map(|x| generate(arena, consts, blocks, symbs.clone(), &*x))
                            .unwrap_or(vec![Operation {
                                operation: Instruction::PushNil,
                                span: Span::new(),
                            }]),
                    );
                    start.append(
                        &mut by
                            .clone()
                            .map(|x| generate(arena, consts, blocks, symbs.clone(), &*x))
                            .unwrap_or(vec![Operation {
                                operation: Instruction::PushNil,
                                span: Span::new(),
                            }]),
                    );

                    start.push(Operation {
                        operation: Instruction::RangeLoop(block_idx),
                        span: thingy.span,
                    });
                    start
                }
                NodeData::Ident(iden) => {
                    vec![
                        Operation {
                            operation: symbs.get(&iden).unwrap().push(),
                            span: thingy.span,
                        },
                        Operation {
                            operation: Instruction::CreateIter,
                            span: node.span,
                        },
                        Operation {
                            operation: Instruction::Iterate(block_idx),
                            span: node.span,
                        },
                    ]
                }
                s => todo!("{s:?}"),
            };
            let mut block = generate(arena, consts, blocks, symbs.clone(), &block);
            let mut filt = block.iter().enumerate().filter_map(|(i, op)| {
                if let Operation { operation, span } = op
                    && let Instruction::PushLocal(var) = operation
                    && *var == local.index
                {
                    Some(i)
                } else {
                    None
                }
            });
            let cnt = filt.clone().count();

            if cnt == 1
                && let Some(0) = filt.next()
            {
                block.remove(0);
            } else {
                block.insert(
                    0,
                    Operation {
                        operation: Instruction::StoreLocal(local.index),
                        span: iden.span,
                    },
                );
            }
            blocks[block_idx] = block;
            range_thingy
        }
        NodeData::Subscript(ast_node, ast_node1, ast_node2, ast_node3) => {
            if let None = ast_node2
                && let None = ast_node3
            {
                let mut i = generate(arena, consts, blocks, symbs.clone(), &ast_node);
                i.append(&mut generate(
                    arena,
                    consts,
                    blocks,
                    symbs.clone(),
                    &ast_node1,
                ));
                i.push(Operation {
                    operation: Instruction::ListGet(None),
                    span: node.span,
                });
                i
            } else {
                todo!()
            }
        }
        NodeData::Internal(var) => match &*var {
            "@current" => vec![Operation {
                operation: Instruction::IterCurrent,
                span: node.span,
            }],
            _ => todo!("{var}"),
        },
        e => todo!("{e:?}"),
        // NodeData::Break => Operation {
        //     operation: Instruction::Break,
        //     span: node.span,
        // },
        // NodeData::Continue => Operation {
        //     operation: Instruction::Continue,
        //     span: node.span,
        // },
    }
}
pub fn register(arena: &mut Dropless, string: String) -> &'static [u8] {
    let byte_str = string.as_bytes();
    let byte_str: &[u8] = arena.alloc_slice(byte_str);
    let byte_str: &'static [u8] = unsafe { &*(byte_str as *const [u8]) };
    return byte_str;
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let file = std::fs::read_to_string(args.get(1).expect("provide a file!").clone())
        .expect("my fileeeee");
    let mut arena = &mut Default::default();
    let file = register(arena, file);
    let file: &'static str = unsafe { str::from_utf8_unchecked(file) };
    let file = JedParser::parse(Rule::Program, file);
    match file {
        Ok(mut pairs) => {
            let ast: Node = pairs.nth(0).unwrap().into();

            let mut const_table = HashMap::new();
            let mut const_vec = Vec::new();
            let mut i = 0;
            for x in ast.find_literals() {
                const_table.entry(x.as_string()).or_insert_with(|| {
                    const_vec.push(x.as_string());
                    let old = i.clone();
                    i += 1;
                    old
                });
            }

            let blocks = &mut Default::default();
            let generate = generate(&mut arena, &const_table, blocks, SymbolTable::new(), &ast);
            println!(
                "{:?}",
                blocks
                    .into_iter()
                    .map(|x| x.iter().map(|x| x.operation).collect())
                    .collect::<Vec<Vec<_>>>()
            );

            let program = Program::from_stuff(const_vec.as_slice(), blocks.as_slice());
            let mut vm = VM::new(program, false);
            vm.run();
        }
        Err(e) => eprintln!("{}", e),
    }
}
