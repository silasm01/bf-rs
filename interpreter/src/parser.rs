use std::{mem::discriminant, vec};

#[derive(PartialEq, Debug, Copy, Clone)]
pub(crate) enum Instruction {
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
    Scan(i8)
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

    parsed = simple_squish(parsed);

    // println!("{:?}", parsed);
    // exit(0);

    parsed = clear_loop(parsed);

    parsed = scan_loop(parsed);

    let movetable;

    // println!("{:?}", parsed);
    // exit(0);

    (parsed, movetable) = jump_table(parsed);

    (parsed, movetable)
}

fn jump_table(program: Vec<Instruction>) -> (Vec<Instruction>, Vec<usize>) {
    let mut parsed: Vec<Instruction> = vec![];

    let mut opening_brackets = vec![];

    let mut movetable: Vec<usize> = vec![];

    let mut move_brackets: Vec<(usize, usize)> = vec![];

    for (i, instruction) in program.iter().enumerate() {
        match instruction {
            Instruction::JumpIfNonZero(_) => {
                let start = opening_brackets.pop().unwrap();
                parsed.push(Instruction::JumpIfNonZero(start));
                parsed[start] = Instruction::JumpIfZero(i);

                let (pos,s) = move_brackets.pop().unwrap();
                movetable.push(s);
                movetable[pos] = s;

                move_brackets.iter_mut().for_each(|(_,t)| *t += 1);
            },

            Instruction::JumpIfZero(_) => {
                opening_brackets.push(i);
                parsed.push(Instruction::JumpIfZero(0));

                movetable.push(0);

                move_brackets.push((movetable.len()-1, 0));

                move_brackets.iter_mut().for_each(|(_,t)| *t += 1);
            },

            Instruction::Add(count) | Instruction::Sub(count) | Instruction::Left(count) | Instruction::Right(count)=> {
                parsed.push(*instruction);

                movetable.push(*count as usize);
                move_brackets.iter_mut().for_each(|(_,t)| *t += *count as usize);
            }

            Instruction::Scan(_) | Instruction::Clear => {
                parsed.push(*instruction);

                movetable.push(3);
                move_brackets.iter_mut().for_each(|(_,t)| *t += 3);
            }

            _ => {
                movetable.push(1);
                move_brackets.iter_mut().for_each(|(_,t)| *t += 1);

                parsed.push(*instruction);
            }
        }
        // println!("{:?}", parsed);
    }

    (parsed, movetable)
}

fn simple_squish(program: Vec<Instruction>) -> Vec<Instruction> {
    let mut parsed = vec![];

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
        } else if discriminant(&chunk[0]) == discriminant(&Instruction::Sub(0)) {
            for instruction in chunk {
                if let Instruction::Sub(i) = instruction {
                    amount += i
                }
            }
            parsed.push(Instruction::Sub(amount));
        } else if discriminant(&chunk[0]) == discriminant(&Instruction::Right(0)) {
            for instruction in chunk {
                if let Instruction::Right(i) = instruction {
                    amount += i
                }
            } 
            parsed.push(Instruction::Right(amount));
        } else if discriminant(&chunk[0]) == discriminant(&Instruction::Left(0)) {
            for instruction in chunk {
                if let Instruction::Left(i) = instruction {
                    amount += i
                }
            } 
            parsed.push(Instruction::Left(amount));
        } else {
            for instruction in chunk {
                parsed.push(*instruction);
            }
        }
    }

    parsed
}

fn clear_loop(program: Vec<Instruction>) -> Vec<Instruction>{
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
    }

    prog
}

fn scan_loop(program: Vec<Instruction>) -> Vec<Instruction> {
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
    }

    prog
}