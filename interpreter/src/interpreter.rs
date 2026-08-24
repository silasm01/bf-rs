/// Potential Optimizations/Fixes:
///  Convert code to instruction Enum
///     - Allows for grouping same instructions together
///     - Fixes loop behaviour not being correct. (Might make reversing basically free) (Jump tables)
///  Chunk growth for tapes (Might be fixed with instruction enum as they can just be batched together)
///  Specific optimizations:
///     - [<]/[>] (Just look for nearest non-zero cell)
///     - [-]/[+] (Set cell to 0)
///
use std::{collections::VecDeque, vec};

use crate::{
    InterpreterMode::Running,
    parser::{Instruction, parse},
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum InterpreterMode {
    Running,
    WaitingForInput,
    Finished,
}

#[derive(Clone)]
pub struct Interpreter {
    pub tape: Vec<u8>,
    pub pointer: usize,
    pub parsed_pc: usize,
    pub parsed_program: Vec<Instruction>,
    pub mode: InterpreterMode,
    pub output: Vec<u8>,
    pub input_queue: VecDeque<u8>,
    pub step_count: u64,
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            tape: vec![0],
            pointer: 0,
            parsed_pc: 0,
            parsed_program: vec![],
            mode: InterpreterMode::Finished,
            output: vec![],
            input_queue: VecDeque::new(),
            step_count: 0,
        }
    }

    pub fn step(&mut self) {
        if self.mode == InterpreterMode::Finished {
            return;
        }

        if self.mode == InterpreterMode::WaitingForInput {
            return;
        }

        self.step_inner();
    }

    #[inline]
    pub fn step_inner(&mut self) {
        match &self.parsed_program[self.parsed_pc] {
            Instruction::Add(count) => {
                self.tape[self.pointer] = self.tape[self.pointer].wrapping_add(*count);
            }
            Instruction::Sub(count) => {
                self.tape[self.pointer] = self.tape[self.pointer].wrapping_sub(*count);
            }
            Instruction::Clear => {
                self.tape[self.pointer] = 0;
            }
            Instruction::Scan(dir) => {
                while self.tape[self.pointer] != 0 {
                    if *dir == 1 {
                        self.pointer += 1;
                        while self.pointer >= self.tape.len() {
                            // self.tape.push(0);
                            self.tape.resize(self.tape.len() * 2, 0);
                        }
                    } else {
                        self.pointer = self.pointer.saturating_sub(1);
                    }
                }
            }

            Instruction::Left(count) => {
                self.pointer = self.pointer.saturating_sub(*count as usize);
            } //<
            Instruction::Right(count) => {
                self.pointer += *count as usize;

                while self.pointer >= self.tape.len() {
                    self.tape.resize(self.tape.len() * 2, 0);
                }
            } //>
            Instruction::Output => {
                self.output.push(self.tape[self.pointer]);
            } //.

            Instruction::JumpIfNonZero(i) => {
                if self.tape[self.pointer] != 0 {
                    self.parsed_pc = *i;
                    self.parsed_pc -= 1;
                }
            }

            Instruction::JumpIfZero(i) => {
                if self.tape[self.pointer] == 0 {
                    self.parsed_pc = *i;
                    self.parsed_pc -= 1;
                }
            }

            Instruction::Input => {
                if self.input_queue.len() > 0 {
                    let t = self.input_queue.pop_front().unwrap();
                    self.tape[self.pointer] = t;
                } else {
                    self.mode = InterpreterMode::WaitingForInput;
                    return;
                }
            } //,

            Instruction::MultMove(i) => {
                let src = self.tape[self.pointer];
                if src != 0 {
                    while self.pointer.strict_add_signed(i[0].0 as isize + 1) > self.tape.len() {
                        self.tape.resize(self.tape.len() * 2, 0);
                    }

                    for mult in i {
                        self.tape[self.pointer.strict_add_signed(mult.0 as isize)] = self.tape
                            [self.pointer.strict_add_signed(mult.0 as isize)]
                        .wrapping_add(
                            src.wrapping_mul(mult.1 as u8),
                        );
                    }

                    self.tape[self.pointer] = 0;
                }
            }
        }

        self.parsed_pc += 1;

        self.step_count += 1;

        if self.parsed_pc >= self.parsed_program.len() {
            self.mode = InterpreterMode::Finished;
            return;
        }
    }

    pub fn load_program(&mut self, program: &str) -> Vec<usize> {
        // (self.parsed_program, self.movetable) = parse(program.to_string());
        
        let uncompressed_lengths; 
        (self.parsed_program, uncompressed_lengths) = parse(program.to_string());
        // println!("{:?}", self.parsed_program);

        // #[cfg(feature = "bench-internals")]
        // self.parsed_program.iter().enumerate().for_each(|(i, _)| {
        //     self.loop_count.push((i, 0));
        // });

        // println!("{:?}", self.visit_count);

        self.mode = InterpreterMode::Running;

        uncompressed_lengths
    }

    pub fn send_input(&mut self, char: u8) {
        if self.mode != InterpreterMode::WaitingForInput {
            return;
        }

        self.tape[self.pointer] = char;
        self.mode = InterpreterMode::Running;
    }

    pub fn queue_inputs(&mut self, items: Vec<u8>) {
        self.input_queue.append(&mut VecDeque::from(items));
    }

    pub fn run(&mut self) {
        while self.mode == Running {
            self.step_inner();
        }
    }
}
