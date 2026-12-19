use crate::{
    error::ProgramErrorKind,
    object::{Object, ObjectKind},
    operation::{Instruction, Response},
};

fn sin(args: &[Object]) -> Response {
    let obj = &args[0];
    match obj.kind {
        ObjectKind::Integer => {
            Response::FunctionReturn(Some(((obj.integer() as f64).sin() as i64).into()))
        }
        ObjectKind::Float => Response::FunctionReturn(Some(obj.float().sin().into())),
        _ => Response::Error(ProgramErrorKind::TypeError(
            ObjectKind::Integer,
            args[0].kind,
        )),
    }
}

fn cos(args: &[Object]) -> Response {
    let obj = &args[0];
    match obj.kind {
        ObjectKind::Integer => {
            Response::FunctionReturn(Some(((obj.integer() as f64).cos() as i64).into()))
        }
        ObjectKind::Float => Response::FunctionReturn(Some(obj.float().cos().into())),
        _ => Response::Error(ProgramErrorKind::TypeError(
            ObjectKind::Integer,
            args[0].kind,
        )),
    }
}

fn sqrt(operands: &[Object]) -> Response {
    let obj = &operands[0];
    let result = match obj.kind {
        ObjectKind::Integer => Some(obj.integer().isqrt().into()),
        ObjectKind::Float => Some(obj.float().sqrt().into()),
        ObjectKind::UnsignedInt => todo!(),
        ObjectKind::RustObject => unsafe {
            let res = (*obj.rust_object()).jed_sqrt();
            return Response::ExternReturn(res.map(|o| Box::leak(o).into()));
        },
        _ => return Response::Error(ProgramErrorKind::TodoError),
    };
    Response::ExternReturn(result)
}

pub const INTERNAL: bool = false;
pub const MODULE: &[u8] = b"math";
pub const FUNCTIONS: &[Instruction] = &[
    Instruction::ExternFunc(b"sin", 1, sin),
    Instruction::ExternFunc(b"cos", 1, cos),
    Instruction::ExternFunc(b"sqrt", 1, sqrt),
];
