use std::{collections::HashMap, mem::discriminant, vec};

use crate::parser::Instruction::{JumpIfNonZero, JumpIfZero};

#[derive(PartialEq, Debug, Clone)]
pub enum Instruction {
    Add(u8),
    Sub(u8),

    Right(u8),
    Left(u8),

    Input,
    Output,

    JumpIfZero(usize),
    JumpIfNonZero(usize),

    // Extended
    Clear,
    Scan(i8),
    // MultMove(i8, i8)
    MultMove(Vec<(i8,i8)>)
}

fn to_instructions(program: String) -> Vec<Instruction> {
    let mut parsed = vec![];

    for i in program.as_bytes() {
        match i {
            43 => parsed.push(Instruction::Add(1)),
            45 => parsed.push(Instruction::Sub(1)),
            60 => parsed.push(Instruction::Left(1)),
            62 => parsed.push(Instruction::Right(1)),
            46 => parsed.push(Instruction::Output),
            91 => parsed.push(Instruction::JumpIfZero(0)),
            93 => parsed.push(Instruction::JumpIfNonZero(0)),
            44 => parsed.push(Instruction::Input),
            _ => (),
        }
    }

    parsed
}

pub(crate) fn parse(program: String) -> (Vec<Instruction>, Vec<usize>) {
    let mut parsed: Vec<Instruction> = to_instructions(program);
    let mut uncompressed_lengths: Vec<usize> = parsed.iter().map(|_| 1).collect();

    parsed = simple_squish(parsed, &mut uncompressed_lengths);

    parsed = mult_move(parsed, &mut uncompressed_lengths);

    parsed = clear_loop(parsed, &mut uncompressed_lengths);

    parsed = scan_loop(parsed, &mut uncompressed_lengths);

    parsed = jump_table(parsed);

    // println!("Uncom: {:?}", uncompressed_lengths);

    (parsed, uncompressed_lengths)
}

fn simple_squish(program: Vec<Instruction>, uncompressed_lengths: &mut Vec<usize>) -> Vec<Instruction> {
    let mut parsed = vec![];
    let mut new_uncompressed: Vec<usize> = vec![];

    let chunked: Vec<&[Instruction]> = program.chunk_by(|a, b| discriminant(a) == discriminant(b)).collect();

    for chunk in chunked {
        let mut amount = 0;
        if discriminant(&chunk[0]) == discriminant(&Instruction::Add(0)) {
            for instruction in chunk {
                if let Instruction::Add(i) = instruction {
                    amount += i
                }
            }
            parsed.push(Instruction::Add(amount));
            new_uncompressed.push(amount as usize);
        } else if discriminant(&chunk[0]) == discriminant(&Instruction::Sub(0)) {
            for instruction in chunk {
                if let Instruction::Sub(i) = instruction {
                    amount += i
                }
            }
            parsed.push(Instruction::Sub(amount));
            new_uncompressed.push(amount as usize);
        } else if discriminant(&chunk[0]) == discriminant(&Instruction::Right(0)) {
            for instruction in chunk {
                if let Instruction::Right(i) = instruction {
                    amount += i
                }
            } 
            parsed.push(Instruction::Right(amount));
            new_uncompressed.push(amount as usize);
        } else if discriminant(&chunk[0]) == discriminant(&Instruction::Left(0)) {
            for instruction in chunk {
                if let Instruction::Left(i) = instruction {
                    amount += i
                }
            } 
            parsed.push(Instruction::Left(amount));
            new_uncompressed.push(amount as usize);
        } else {
            for instruction in chunk {
                parsed.push(instruction.clone());
                new_uncompressed.push(1);
            }
        }
    }

    *uncompressed_lengths = new_uncompressed;

    parsed
}

fn find_end(program: &Vec<Instruction>, start: usize) -> Option<usize> {
    let mut depth = 0;
    for i in start..program.len() {
        match program[i] {
            JumpIfZero(_) => depth += 1,
            JumpIfNonZero(_) => {
                depth -= 1;
                
                if depth == 0 {
                    return Some(i)
                }
            },
            _ => {}
        }
    }
    None
}

fn is_mult_move(program: &Vec<Instruction>, start: usize, end: usize) -> Option<(usize, usize, HashMap<i8, i8>)> {
    let body = &program[start+1..end];

    // println!("Body: {:?}", body);

    if body.is_empty() {
        return None;
    }


    let (first, rest) = body.split_first().unwrap();
    if first != &Instruction::Sub(1) {
        return None;
    }

    let mut offset: i8 = 0;
    let mut targets: HashMap<i8, i8> = HashMap::new();

    for instr in rest {
        match instr {
            Instruction::Right(n) => offset += *n as i8,
            Instruction::Left(n) => offset -= *n as i8,
            Instruction::Add(n) => *targets.entry(offset).or_insert(0) += *n as i8,
            Instruction::Sub(n) => *targets.entry(offset).or_insert(0) -= *n as i8,
            _ => return None
        }
    }

    if offset != 0 {
        return None;
    }

    if targets.is_empty() {
        return None;
    }

    Some((start, end, targets))

}

fn get_loops(program: Vec<Instruction>) -> Vec<(usize, usize, HashMap<i8, i8>)> {
    let mut loops = Vec::new();

    for (i, instruction) in program.iter().enumerate() {
        if let Instruction::JumpIfZero(_) = *instruction {
            if let Some(end) = find_end(&program, i) {
                if let Some(mult_loop) = is_mult_move(&program, i, end) {
                    loops.push(mult_loop);
                }
            }
        }
    }

    loops
}

fn mult_move(program: Vec<Instruction>, uncompressed_lengths: &mut Vec<usize>) -> Vec<Instruction> {
    let mut prog = program.clone();

    let mut loops = get_loops(program);

    if loops.is_empty() {
        return prog;
    }

    loops.reverse();

    for l in loops {
        let mut sort = l.2.iter().map(|i| (*i.0, *i.1)).collect::<Vec<_>>();

        sort.sort_by_key(|f| f.0);
        sort.reverse();

        prog[l.0] = Instruction::MultMove(sort);

        prog.drain(l.0+1..l.1+1);

        uncompressed_lengths[l.0] = uncompressed_lengths[l.0..l.1+1].iter().sum();
        uncompressed_lengths.drain(l.0+1..l.1+1);
    }

    prog
}

fn clear_loop(program: Vec<Instruction>, uncompressed_lengths: &mut Vec<usize>) -> Vec<Instruction>{
    let mut prog = program.clone(); 

    let mut loops: Vec<usize> = program
    .windows(3)
    .enumerate()
    .filter(|(_, window)| {
        discriminant(&window[0]) == discriminant(&Instruction::JumpIfZero(0))
            && (&window[1] == &Instruction::Add(1) || &window[1] == &Instruction::Sub(1))
            && discriminant(&window[2]) == discriminant(&Instruction::JumpIfNonZero(0))
    }).map(|(i,_)| i).collect();

    loops.reverse();

    for l in loops {
        prog[l] = Instruction::Clear;
        prog.drain(l+1..l+3);

        uncompressed_lengths[l] = 3;
        uncompressed_lengths.drain(l+1..l+3);
    }

    prog
}

fn scan_loop(program: Vec<Instruction>, uncompressed_lengths: &mut Vec<usize>) -> Vec<Instruction> {
    let mut prog = program.clone(); 

    let mut loops: Vec<(usize, i8)> = program
    .windows(3)
    .enumerate()
    .filter(|(_, window)| {
        discriminant(&window[0]) == discriminant(&Instruction::JumpIfZero(0))
            && (&window[1] == &Instruction::Right(1) || &window[1] == &Instruction::Left(1))
            && discriminant(&window[2]) == discriminant(&Instruction::JumpIfNonZero(0))
    }).map(|(i, window)| (i, match window[1] {
        Instruction::Left(1) => -1,
        Instruction::Right(1) => 1,
        _ => 0
    })).collect();

    // exit(0);
    loops.reverse();
    for (l,dir) in loops {
        prog[l] = Instruction::Scan(dir);
        prog.drain(l+1..l+3);

        uncompressed_lengths[l] = 3;
        uncompressed_lengths.drain(l+1..l+3);
    }

    prog
}

fn jump_table(program: Vec<Instruction>) -> Vec<Instruction> {
    let mut parsed: Vec<Instruction> = vec![];

    let mut opening_brackets = vec![];

    for (i, instruction) in program.iter().enumerate() {
        match instruction {
            Instruction::JumpIfNonZero(_) => {
                let start = opening_brackets.pop().unwrap();
                parsed.push(Instruction::JumpIfNonZero(start));
                parsed[start] = Instruction::JumpIfZero(i);
            },

            Instruction::JumpIfZero(_) => {
                opening_brackets.push(i);
                parsed.push(Instruction::JumpIfZero(0));
            },

            _ => {
                parsed.push(instruction.clone());
            }
        }
    }

    parsed
}