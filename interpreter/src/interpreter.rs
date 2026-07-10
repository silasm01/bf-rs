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
    InterpreterMode::Running, parser::{Instruction, parse},
};

#[derive(Clone, Copy, PartialEq)]
pub enum InterpreterMode {
    Running,
    WaitingForInput,
    Finished
}

#[derive(Clone)]
pub struct Interpreter {
    pub tape: Vec<u8>,
    pub pointer: usize,
    pub pc: usize,
    pub parsed_pc: usize,
    pub program: String,
    parsed_program: Vec<Instruction>,
    pub mode: InterpreterMode,
    pub output: Vec<u8>,
    pub input_queue: VecDeque<u8>,
    pub step_count: u64,
    pub movetable: Vec<usize>
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            tape: vec![0],
            pointer: 0,
            pc: 0,
            parsed_pc: 0,
            program: "".to_string(),
            parsed_program: vec![],
            mode: InterpreterMode::Finished,
            output: vec![],
            input_queue: VecDeque::new(),
            step_count: 0,
            movetable: vec![]
        }
    }

    pub fn step(&mut self) {
        if self.mode == InterpreterMode::Finished {
            return;
        }

        if self.mode == InterpreterMode::WaitingForInput {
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

            Instruction::Left(count) => {
                self.pointer = self.pointer.saturating_sub(count as usize);
                self.pc += self.movetable[self.parsed_pc];
            } //<
            Instruction::Right(count) => {
                self.pointer += count as usize;

                if self.pointer >= self.tape.len() {
                    for _ in 0..(self.pointer - self.tape.len()+1) {
                        self.tape.push(0);
                    }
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
                    self.mode = InterpreterMode::WaitingForInput;
                }
            } //,
        }

        if !jump{
            self.parsed_pc += 1;
        }
        self.step_count += 1;

        if self.parsed_pc >= self.parsed_program.len() {
            self.mode = InterpreterMode::Finished;
            return;
        }
    }

    pub fn load_program(&mut self, program: &str) {
        (self.parsed_program, self.movetable) = parse(program.to_string());
        // println!("{:?}", self.parsed_program);

        self.mode = InterpreterMode::Running;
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
            self.step();
        }
    }
}