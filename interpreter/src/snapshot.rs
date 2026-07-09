use std::collections::VecDeque;

use crate::{Interpreter, InterpreterMode};

#[derive(PartialEq)]
pub struct Snapshot {
    pub tape: Vec<u8>,
    pub pointer: usize,
    pub pc: usize,
    pub program: String,
    pub mode: InterpreterMode,
    pub output: Vec<u8>,
    pub input_queue: VecDeque<u8>,
    pub step_count: u64,
}

impl From<&Interpreter> for Snapshot {
    fn from(value: &Interpreter) -> Self {
        Snapshot {
            tape: value.tape.clone(),
            pointer: value.pointer,
            pc: value.pc,
            program: value.program.clone(),
            mode: value.mode,
            output: value.output.clone(),
            input_queue: value.input_queue.clone(),
            step_count: value.step_count,
        }
    }
}
