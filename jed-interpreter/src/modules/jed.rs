use std::fmt::Display;

use crate::{
    error::ProgramErrorKind,
    memory::{list::List, stack::Stack},
    object::{Object, ObjectKind},
    operation::{Instruction, Response},
};

pub fn add(operands: &[Object]) -> Response {
    let (left, right) = (&operands[0], &operands[1]);
    let result = match (left.kind, right.kind) {
        (ObjectKind::Integer, ObjectKind::Integer) => {
            Some((left.integer() + right.integer()).into())
        }
        (ObjectKind::Float, ObjectKind::Float) => Some((left.float() + right.float()).into()),
        (ObjectKind::Float, ObjectKind::Integer) => {
            Some((left.float() + right.integer() as f64).into())
        }
        (ObjectKind::Integer, ObjectKind::Float) => {
            Some((left.integer() as f64 + right.float()).into())
        }
        (ObjectKind::String, ObjectKind::String) => todo!(),
        (ObjectKind::RustObject, ObjectKind::RustObject) => unsafe {
            let res = (*left.rust_object()).jed_add(*right.rust_object());
            return Response::BinOpReturn(res.map(|o| Box::leak(o).into()));
        },
        _ => return Response::Error(ProgramErrorKind::TodoError),
    };
    Response::BinOpReturn(result)
}

pub fn sub(operands: &[Object]) -> Response {
    let (left, right) = (&operands[0], &operands[1]);
    let result = match (left.kind, right.kind) {
        (ObjectKind::Integer, ObjectKind::Integer) => {
            match left.integer().checked_sub(right.integer()) {
                Some(v) => Some(v.into()),
                None => {
                    return Response::Error(ProgramErrorKind::Overflow(
                        left.integer(),
                        right.integer(),
                    ));
                }
            }
        }
        // (ObjectKind::UnsignedInt, ObjectKind::UnsignedInt) => {
        //     match left.unsigned().checked_sub(right.unsigned()) {
        //         Some(v) => Some(v.into()),
        //         None => {
        //             return Response::Error(
        //                 ProgramErrorKind::TodoError, // left.unsigned(),
        //                                              // right.unsigned(),
        //                                              // )
        //             );
        //         }
        //     }
        // }
        (ObjectKind::Float, ObjectKind::Float) => Some((left.float() - right.float()).into()),
        (ObjectKind::RustObject, ObjectKind::RustObject) => unsafe {
            let res = (*left.rust_object()).jed_sub(*right.rust_object());
            return Response::BinOpReturn(res.map(|o| Box::leak(o).into()));
        },
        _ => {
            println!("left: {}", left.kind);
            println!("right: {}", right.kind);

            return Response::Error(ProgramErrorKind::TypeError(left.kind, right.kind));
        }
    };
    Response::BinOpReturn(result)
}

pub fn mul(operands: &[Object]) -> Response {
    let (left, right) = (&operands[0], &operands[1]);
    let result = match (left.kind, right.kind) {
        (ObjectKind::Integer, ObjectKind::Integer) => {
            match left.integer().checked_mul(right.integer()) {
                Some(v) => Some(v.into()),
                None => {
                    return Response::Error(ProgramErrorKind::Overflow(
                        left.integer(),
                        right.integer(),
                    ));
                }
            }
        }
        (ObjectKind::Float, ObjectKind::Float) => Some((left.float() * right.float()).into()),
        (ObjectKind::RustObject, ObjectKind::RustObject) => unsafe {
            let res = (*left.rust_object()).jed_mul(*right.rust_object());
            return Response::BinOpReturn(res.map(|o| Box::leak(o).into()));
        },
        (d, a) => {
            println!("{d:?} {a:?}");
            return Response::Error(ProgramErrorKind::TodoError);
        }
    };
    Response::BinOpReturn(result)
}

pub fn div(operands: &[Object]) -> Response {
    let (left, right) = (&operands[0], &operands[1]);
    let result = match (left.kind, right.kind) {
        (ObjectKind::Integer, ObjectKind::Integer) => {
            if right.integer() == 0 {
                return Response::Error(ProgramErrorKind::DivByZero);
            }
            Some((left.integer() / right.integer()).into())
        }
        (ObjectKind::Float, ObjectKind::Float) => Some((left.float() / right.float()).into()),
        (ObjectKind::RustObject, ObjectKind::RustObject) => unsafe {
            let res = (*left.rust_object()).jed_div(*right.rust_object());
            return Response::BinOpReturn(res.map(|o| Box::leak(o).into()));
        },
        _ => return Response::Error(ProgramErrorKind::TodoError),
    };
    Response::BinOpReturn(result)
}

pub fn modulus(operands: &[Object]) -> Response {
    let (left, right) = (&operands[0], &operands[1]);
    let result = match (left.kind, right.kind) {
        (ObjectKind::Integer, ObjectKind::Integer) => {
            if right.integer() == 0 {
                return Response::Error(ProgramErrorKind::DivByZero);
            }
            Some((left.integer() % right.integer()).into())
        }
        (ObjectKind::Float, ObjectKind::Float) => Some((left.float() % right.float()).into()),
        (ObjectKind::RustObject, ObjectKind::RustObject) => unsafe {
            let res = (*left.rust_object()).jed_mod(*right.rust_object());
            return Response::BinOpReturn(res.map(|o| Box::leak(o).into()));
        },
        _ => return Response::Error(ProgramErrorKind::TodoError),
    };
    Response::BinOpReturn(result)
}

pub fn eq(operands: &[Object]) -> Response {
    let (left, right) = (&operands[0], &operands[1]);
    let result = match (left.kind, right.kind) {
        (ObjectKind::Integer, ObjectKind::Integer) => {
            Some((left.integer() == right.integer()).into())
        }
        (ObjectKind::Float, ObjectKind::Float) => Some((left.float() == right.float()).into()),
        (ObjectKind::RustObject, ObjectKind::RustObject) => unsafe {
            let res = (*left.rust_object()).jed_eq(*right.rust_object());
            return Response::BinOpReturn(res.map(|o| o.into()));
        },
        _ => return Response::Error(ProgramErrorKind::TodoError),
    };
    Response::BinOpReturn(result)
}

pub fn lesser(operands: &[Object]) -> Response {
    let (left, right) = (&operands[0], &operands[1]);
    let result = match (left.kind, right.kind) {
        (ObjectKind::Integer, ObjectKind::Integer) => {
            Some((left.integer() < right.integer()).into())
        }
        (ObjectKind::Float, ObjectKind::Float) => Some((left.float() < right.float()).into()),
        (ObjectKind::RustObject, ObjectKind::RustObject) => unsafe {
            let res = (*left.rust_object()).jed_lt(*right.rust_object());
            return Response::BinOpReturn(res.map(|o| o.into()));
        },
        _ => return Response::Error(ProgramErrorKind::TodoError),
    };
    Response::BinOpReturn(result)
}

pub fn greater(operands: &[Object]) -> Response {
    let (left, right) = (&operands[0], &operands[1]);
    let result = match (left.kind, right.kind) {
        (ObjectKind::Integer, ObjectKind::Integer) => {
            Some((left.integer() > right.integer()).into())
        }
        (ObjectKind::Float, ObjectKind::Float) => Some((left.float() > right.float()).into()),
        (ObjectKind::RustObject, ObjectKind::RustObject) => unsafe {
            let res = (*left.rust_object()).jed_gt(*right.rust_object());
            return Response::BinOpReturn(res.map(|o| o.into()));
        },
        _ => return Response::Error(ProgramErrorKind::TodoError),
    };
    Response::BinOpReturn(result)
}

pub fn lesseq(operands: &[Object]) -> Response {
    let (left, right) = (&operands[0], &operands[1]);
    let result = match (left.kind, right.kind) {
        (ObjectKind::Integer, ObjectKind::Integer) => {
            Some((left.integer() <= right.integer()).into())
        }
        (ObjectKind::Float, ObjectKind::Float) => Some((left.float() <= right.float()).into()),
        (ObjectKind::RustObject, ObjectKind::RustObject) => unsafe {
            let res = (*left.rust_object()).jed_le(*right.rust_object());
            return Response::BinOpReturn(res.map(|o| o.into()));
        },
        _ => return Response::Error(ProgramErrorKind::TodoError),
    };
    Response::BinOpReturn(result)
}

pub fn greateq(operands: &[Object]) -> Response {
    let (left, right) = (&operands[0], &operands[1]);
    let result = match (left.kind, right.kind) {
        (ObjectKind::Integer, ObjectKind::Integer) => {
            Some((left.integer() >= right.integer()).into())
        }
        (ObjectKind::Float, ObjectKind::Float) => Some((left.float() >= right.float()).into()),
        (ObjectKind::RustObject, ObjectKind::RustObject) => unsafe {
            let res = (*left.rust_object()).jed_ge(*right.rust_object());
            return Response::BinOpReturn(res.map(|o| o.into()));
        },
        _ => return Response::Error(ProgramErrorKind::TodoError),
    };
    Response::BinOpReturn(result)
}

pub fn and(operands: &[Object]) -> Response {
    let (left, right) = (&operands[0], &operands[1]);
    let result = match (left.kind, right.kind) {
        (ObjectKind::Bool, ObjectKind::Bool) => Some((left.bool() && right.bool()).into()),
        (ObjectKind::RustObject, ObjectKind::RustObject) => unsafe {
            let res = (*left.rust_object()).jed_and(*right.rust_object());
            return Response::BinOpReturn(res.map(|o| o.into()));
        },
        _ => return Response::Error(ProgramErrorKind::TodoError),
    };
    Response::BinOpReturn(result)
}

pub fn or(operands: &[Object]) -> Response {
    let (left, right) = (&operands[0], &operands[1]);
    let result = match (left.kind, right.kind) {
        (ObjectKind::Bool, ObjectKind::Bool) => Some((left.bool() || right.bool()).into()),
        (ObjectKind::RustObject, ObjectKind::RustObject) => unsafe {
            let res = (*left.rust_object()).jed_or(*right.rust_object());
            return Response::BinOpReturn(res.map(|o| o.into()));
        },
        _ => return Response::Error(ProgramErrorKind::TodoError),
    };
    Response::BinOpReturn(result)
}

pub fn pow(operands: &[Object]) -> Response {
    let (left, right) = (&operands[0], &operands[1]);
    let result = match (left.kind, right.kind) {
        (ObjectKind::Integer, ObjectKind::Integer) => {
            let exp: u32 = right.integer().try_into().expect("exponent too large");
            Some(left.integer().pow(exp).into())
        }
        (ObjectKind::Float, ObjectKind::Float) => Some((left.float().powf(right.float())).into()),
        (ObjectKind::RustObject, ObjectKind::RustObject) => unsafe {
            let res = (*left.rust_object()).jed_pow(*right.rust_object());
            return Response::BinOpReturn(res.map(|o| Box::leak(o).into()));
        },
        _ => return Response::Error(ProgramErrorKind::TodoError),
    };
    Response::BinOpReturn(result)
}

pub fn root(operands: &[Object]) -> Response {
    let (left, right) = (&operands[0], &operands[1]);
    let result = match (left.kind, right.kind) {
        (ObjectKind::Integer, ObjectKind::Integer) => {
            // root(x, y) is equivalent to x^(1/y)
            let exp = 1.0 / right.float() as f64;
            Some((left.float() as f64).powf(exp).into())
        }
        (ObjectKind::Float, ObjectKind::Float) => {
            Some((left.float().powf(1.0 / right.float())).into())
        }
        (ObjectKind::RustObject, ObjectKind::RustObject) => unsafe {
            let res = (*left.rust_object()).jed_root(*right.rust_object());
            return Response::BinOpReturn(res.map(|o| Box::leak(o).into()));
        },
        _ => return Response::Error(ProgramErrorKind::TodoError),
    };
    Response::BinOpReturn(result)
}

pub fn not(operand: &[Object]) -> Response {
    let operand = &operand[0];
    let result = match operand.kind {
        ObjectKind::Bool => !operand.bool(),
        _ => return Response::Error(ProgramErrorKind::TodoError),
    };
    Response::BinOpReturn(Some(result.into()))
}
pub fn bitwise_not(operand: &[Object]) -> Response {
    let operand = &operand[0];
    let result: Object = match operand.kind {
        ObjectKind::Integer => (!operand.integer()).into(),
        ObjectKind::UnsignedInt => (!operand.unsigned()).into(),
        _ => return Response::Error(ProgramErrorKind::TodoError),
    };
    Response::BinOpReturn(Some(result))
}
pub fn spread(whole_stack: &mut Stack<Object>) -> Response {
    let list = whole_stack.pop().unwrap();
    match list.kind {
        ObjectKind::List => unsafe {
            for obj in (*list.list()).iter() {
                whole_stack.push(obj.clone());
            }
        },
        _ => return Response::Error(ProgramErrorKind::TodoError),
    };
    Response::BinOpReturn(None)
}

pub const FUNCTIONS: &[Instruction] = &[
    Instruction::ExternFunc(b"jedop_add", 2, add),
    Instruction::ExternFunc(b"jedop_sub", 2, sub),
    Instruction::ExternFunc(b"jedop_mul", 2, mul),
    Instruction::ExternFunc(b"jedop_div", 2, div),
    Instruction::ExternFunc(b"jedop_mod", 2, modulus),
    Instruction::ExternFunc(b"jedop_eq", 2, eq),
    Instruction::ExternFunc(b"jedop_lesser", 2, lesser),
    Instruction::ExternFunc(b"jedop_greater", 2, greater),
    Instruction::ExternFunc(b"jedop_lesseq", 2, lesseq),
    Instruction::ExternFunc(b"jedop_greateq", 2, greateq),
    Instruction::ExternFunc(b"jedop_and", 2, and),
    Instruction::ExternFunc(b"jedop_or", 2, or),
    Instruction::ExternFunc(b"jedop_pow", 2, pow),
    Instruction::ExternFunc(b"jedop_root", 2, root),
];
// TODO list of operator functions i want to support
#[derive(Clone, Copy, Debug)]
pub enum BinOpKind {
    // Additive
    Add,
    Sub,

    // Multiplicative
    Mul,
    Div,
    Mod,

    // Exponetial
    Power,
    Root,

    // Comparitive
    Eq,
    LessEq,
    GreatEq,
    Lesser,
    Greater,
    And,
    Or,

    // Bitwise
    BitAnd,
    BitOr,
    Xor,
    BitShLeft,
    BitShRight,
}
impl Display for BinOpKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BinOpKind::Add => write!(f, "+"),
            BinOpKind::Sub => write!(f, "-"),
            BinOpKind::Mul => write!(f, "*"),
            BinOpKind::Div => write!(f, "/"),
            BinOpKind::Mod => write!(f, "%"),
            BinOpKind::Power => write!(f, "**"),
            BinOpKind::Root => write!(f, "root"),
            BinOpKind::Eq => write!(f, "="),
            BinOpKind::LessEq => write!(f, "<="),
            BinOpKind::GreatEq => write!(f, ">="),
            BinOpKind::Lesser => write!(f, "<"),
            BinOpKind::Greater => write!(f, ">"),
            BinOpKind::And => write!(f, "&&"),
            BinOpKind::Or => write!(f, "||"),
            BinOpKind::BitAnd => write!(f, "&"),
            BinOpKind::BitOr => write!(f, "|"),
            BinOpKind::Xor => write!(f, "^"),
            BinOpKind::BitShLeft => write!(f, "<<"),
            BinOpKind::BitShRight => write!(f, ">>"),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum UnOpKind {
    Not,
    BitwiseNot,
    Spread,
}

impl Display for UnOpKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UnOpKind::Not => write!(f, "!"),
            UnOpKind::BitwiseNot => write!(f, "~"),
            UnOpKind::Spread => write!(f, "..."),
        }
    }
}
