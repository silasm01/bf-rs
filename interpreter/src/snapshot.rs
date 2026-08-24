use std::collections::VecDeque;

use crate::{parser::Instruction, threaded::Handler};

#[derive(Clone, Copy, PartialEq)]
pub enum InterpreterStatus {
    Running,
    Paused,
    WaitingForInput,
    Finished,
}

impl std::fmt::Display for InterpreterStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InterpreterStatus::Paused => write!(f, "Step"),
            InterpreterStatus::Running => write!(f, "Run"),
            InterpreterStatus::Finished => write!(f, "Done"),
            InterpreterStatus::WaitingForInput => write!(f, "Input"),
        }
    }
}

#[derive(PartialEq)]
pub struct Snapshot {
    pub tape: Vec<u8>,
    pub pointer: usize,
    pub pc: usize,
    pub program: String,
    pub parsed_program: Vec<Instruction>,
    pub uncompressed_lengths: Vec<usize>,
    pub mode: InterpreterStatus,
    pub output: Vec<u8>,
    pub input_queue: VecDeque<u8>,
    pub step_count: u64,
}

impl From<&Handler> for Snapshot {
    fn from(value: &Handler) -> Self {
        Snapshot {
            tape: value.interpreter.tape.clone(),
            pointer: value.interpreter.pointer,
            pc: value.interpreter.parsed_pc,
            program: value.program.clone(),
            parsed_program: value.interpreter.parsed_program.clone(),
            uncompressed_lengths: value.uncompressed_lengths.clone(),
            mode: value.status(),
            output: value.interpreter.output.clone(),
            input_queue: value.interpreter.input_queue.clone(),
            step_count: value.interpreter.step_count,
        }
    }
}
