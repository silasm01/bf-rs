/// Potential Optimizations/Fixes:
///  Convert code to instruction Enum
///     - Allows for grouping same instructions together
///     - Fixes loop behaviour not being correct. (Might make reversing basically free) (Jump tables)
///  Chunk growth for tapes (Might be fixed with instruction enum as they can just be batched together)
///  Specific optimizations:
///     - [<]/[>] (Just look for nearest non-zero cell)
///     - [-]/[+] (Set cell to 0)
///
use std::{collections::VecDeque, ops::Deref, vec};

use crossbeam_channel::Sender;

use crate::{
    Command, Snapshot,
    parser::{Instruction, parse},
};

#[derive(Clone, Copy, PartialEq)]
pub enum InterpreterMode {
    Step,
    Run,
    Done,
    Input,
}

impl std::fmt::Display for InterpreterMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InterpreterMode::Step => write!(f, "Step"),
            InterpreterMode::Run => write!(f, "Run"),
            InterpreterMode::Done => write!(f, "Done"),
            InterpreterMode::Input => write!(f, "Input"),
        }
    }
}

pub(crate) struct Interpreter {
    pub tape: Vec<u8>,
    pub pointer: usize,
    pub pc: usize,
    pub parsed_pc: usize,
    pub program: String,
    pub parsed_program: Vec<Instruction>,
    pub mode: InterpreterMode,
    pub output: Vec<u8>,
    pub input_queue: VecDeque<u8>,
    pub step_count: u64,
    pub movetable: Vec<usize>
}

impl Interpreter {
    pub(crate) fn new() -> Self {
        Self {
            tape: vec![0],
            pointer: 0,
            pc: 0,
            parsed_pc: 0,
            program: "".to_string(),
            parsed_program: vec![],
            mode: InterpreterMode::Done,
            output: vec![],
            input_queue: VecDeque::new(),
            step_count: 0,
            movetable: vec![]
        }
    }

    pub(crate) fn step(&mut self) {
        if self.mode == InterpreterMode::Done {
            return;
        }

        if self.mode == InterpreterMode::Input {
            return;
        }

        let mut jump = false;

        match self.parsed_program[self.parsed_pc] {
            Instruction::Add(count) => {
                self.tape[self.pointer] = self.tape[self.pointer].wrapping_add(count);
                self.pc += self.movetable[self.parsed_pc];
            }
            Instruction::Sub(count) => {
                self.tape[self.pointer] = self.tape[self.pointer].wrapping_sub(count);
                self.pc += self.movetable[self.parsed_pc];
            }
            Instruction::Clear => {
                self.tape[self.pointer] = 0; 
                self.pc += self.movetable[self.parsed_pc];
            },
            Instruction::Scan(dir) => {
                self.pc += self.movetable[self.parsed_pc];

                while self.tape[self.pointer] != 0 {
                    if dir == 1 {
                        self.pointer += 1;
                        if self.pointer >= self.tape.len() {
                            self.tape.push(0);
                        }
                    } else {
                        self.pointer = self.pointer.saturating_sub(1);
                    }
                }
                // Don't forget the pc increments below — see Bug 2
            }

            Instruction::Left => {
                self.pointer = self.pointer.saturating_sub(1 as usize);
                self.pc += self.movetable[self.parsed_pc];
            } //<
            Instruction::Right => {
                self.pointer += 1 as usize;

                if self.pointer >= self.tape.len() {
                    self.tape.push(0);
                }

                self.pc += self.movetable[self.parsed_pc];
            } //>
            Instruction::Output => {
                self.output.push(self.tape[self.pointer]);
                self.pc += self.movetable[self.parsed_pc];
            } //.

            Instruction::JumpIfNonZero(i) => {
                if self.tape[self.pointer] != 0 {
                    self.parsed_pc = i;
                    self.pc -= self.movetable[self.parsed_pc];
                jump = true;

                }
                self.pc += 1;
            }

            Instruction::JumpIfZero(i) => {
                if self.tape[self.pointer] == 0 {
                    self.parsed_pc = i;
                    self.pc += self.movetable[self.parsed_pc];
                jump = true;

                }
                self.pc += 1;

            }

            Instruction::Input => {
                self.pc += self.movetable[self.parsed_pc];

                if self.input_queue.len() > 0 {
                    let t = self.input_queue.pop_front().unwrap();
                    self.tape[self.pointer] = t as u8;
                } else {
                    self.mode = InterpreterMode::Input;
                }
            } //,
        }

        if !jump{
            self.parsed_pc += 1;
        }
        self.step_count += 1;

        if self.parsed_pc >= self.parsed_program.len() {
            self.mode = InterpreterMode::Done;
            return;
        }
    }

    pub(crate) fn handle_cmd(&mut self, cmd: Command, snap_tx: &Sender<Snapshot>) {
        match cmd {
            Command::Step => {
                if self.mode == InterpreterMode::Done {
                    return;
                }

                if self.mode == InterpreterMode::Input {
                    return;
                }

                self.step();

                snap_tx.send(Snapshot::from(self.deref())).ok();
            }
            Command::Run => {
                if self.mode == InterpreterMode::Step {
                    self.mode = InterpreterMode::Run
                }
            }
            Command::Pause => {
                if self.mode == InterpreterMode::Run {
                    self.mode = InterpreterMode::Step
                }
            }
            Command::LoadProgram(program) => {
                self.program = program.clone();
                (self.parsed_program, self.movetable) = parse(program);
                self.mode = InterpreterMode::Step;

                snap_tx.send(Snapshot::from(self.deref())).ok();
            }
            Command::SendInput(uchar) => {
                if self.mode != InterpreterMode::Input {
                    return;
                }

                self.tape[self.pointer] = uchar;
                self.mode = InterpreterMode::Step;
                snap_tx.send(Snapshot::from(self.deref())).ok();
            }
            Command::QueueInputs(items) => {
                self.input_queue.append(&mut VecDeque::from(items));

                snap_tx.send(Snapshot::from(self.deref())).ok();
            }
        }
    }
}