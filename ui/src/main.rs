use std::collections::HashMap;
use std::{fs, io};

use compiler::lexer;
use crossterm::{event::{self, Event, KeyCode, KeyEventKind}, execute, terminal::{EnterAlternateScreen, LeaveAlternateScreen}};
use interpreter::{InterpreterStatus, Snapshot, threaded::{self, Command}};
use ratatui::{Terminal, backend::CrosstermBackend};

mod draw;

fn main() -> io::Result<()> {
    let program = fs::read_to_string("compiler/tests/full.bs").unwrap();

    let lexed = lexer::lex(program);

    // println!("{:?}", lexed);

    let mut program = compiler::parser::Program {
        tokens: lexed.into_iter().peekable(),
        functions: vec![],
        statements: vec![],
        inlined_statements: vec![],
        counter: 0,
        renamed_locals: HashMap::new()
    };

    program.parse();

    // println!("{:?}", parsed);

    program.inline();

    // println!("{:?}", program.inlined_statements);

    let mut symtab = compiler::symtab::SymbolTable {
        statements: program.inlined_statements,
        codegen: vec![],
        offsets: HashMap::new(),
        current: 0,
        highwater: 0,
        raw_prog: String::new(),
        top_stack: 0,
    };

    symtab.symtab();

    // println!("{:?}", symtab.offsets);

    symtab.codegen();

    // println!("{:?}", symtab.codegen);

    symtab.macros();

    // println!("{:?}", symtab.raw_prog);

    crossterm::terminal::enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;

    // let program = "++++++++++[>++++++++++[>+++++++++++++[>+++++++++++++[>+++++++++++++[>+++++++++++++[>+[+]<-]<-]<-]<-]<-]<-],.".to_string();
    // let program = ">++++>+++<[->[->+>+<<]>><[-<+>]<][-<+>]".to_string();
    let program = symtab.raw_prog;
    // let program = "++++>>>>++++>>>>++++>>>>++++>>>>++++>>>>++++>>>>++++>>>>++++>>>>++++>>>>++++>>>>++++>>>>++++>>>>++++>>>>++++>>>>++++>>>>++++>>>>++++>>>>++++>>>>++++>>>>++++>>>>++++>>>>".to_string();
    // println!("{:?}", fs::exists("interpreter/test_progs/mandelbrot.bf"));
    // let mut program = fs::read_to_string("interpreter/test_progs/array.bf").unwrap();
    // program.retain(|c| !c.is_whitespace());

    // let program = ">>+[-<<--->++>]".to_string();
    // println!("{}", program);

    // exit(0);
    let (int_send, int_rec) = threaded::new();

    let mut init_snapshot: Option<Snapshot> = None;

    int_send.send(Command::LoadProgram(program)).ok();
  
    while init_snapshot == None {
        while let Ok(new_snapshot) = int_rec.try_recv() {
            init_snapshot = Some(new_snapshot);
        };
    }

    // println!("{:?}", init_snapshot.unwrap().parsed_program);

    let mut snapshot = init_snapshot.unwrap();

    loop {
        while let Ok(new_snapshot) = int_rec.try_recv() {
            snapshot = new_snapshot;
        }

        terminal.draw(|frame| draw::draw(frame, &snapshot))?;

        let timeout = std::time::Duration::from_millis(100);

        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {continue;}

                if snapshot.mode == InterpreterStatus::WaitingForInput {
                    if let KeyCode::Char(c) = key.code {
                        int_send.send(Command::SendInput(c as u8)).ok();
                    }
                    continue;
                }

                match key.code {
                    KeyCode::Char('q') => break,

                    KeyCode::Right => {
                        int_send.send(Command::Step).ok();
                    }

                    KeyCode::Char('t') => {
                        int_send.send(Command::QueueInputs(vec![b't', b'b'])).ok();
                    }
                    
                    KeyCode::Char('r') => {
                        match snapshot.mode {
                            InterpreterStatus::Paused => int_send.send(Command::Run).ok(),
                            InterpreterStatus::Running => int_send.send(Command::Pause).ok(),
                            _ => break,
                        };
                    }

                    _ => {}
                }
            }
        }
    }

    execute!(io::stdout(), LeaveAlternateScreen)?;
    crossterm::terminal::disable_raw_mode()?;
    Ok(())
}

// fn main() {
//     // println!("Somehing");


//     // let mut block = String::new();
//     // std::io::stdin().read_line(&mut block).unwrap();
//     // println!("Somehing");


//     let mut interpreter = Interpreter::new();
//     // println!("Somehing");


//     // let mut program = fs::read_to_string("interpreter/test_progs/array.bf").unwrap();
//     // program.retain(|c| !c.is_whitespace());

//     let program = ">++++>+++<[->[->+>+<<]>><[-<+>]<][-<+>]".to_string();
//     // println!("Somehing");

//     interpreter.load_program(&program);

//     println!("Compiled program: {:?}", interpreter.parsed_program);

//     // exit(0);

//     interpreter.run();

//     println!("Ran program");
//     println!("{:?}", interpreter.tape);

//     // interpreter.loop_count.sort_by_key(|k| k.1);

//     // println!("{:?}", interpreter.loop_count);

//     // println!("{}", String::from_utf8(interpreter.output).unwrap());
// }

// fn main() {
//     let mut program = fs::read_to_string("compiler/tests/full.bs").unwrap();

//     let lexed = lexer::lex(program);

//     println!("{:?}", lexed);

//     let mut program = compiler::parser::Program {
//         tokens: lexed.into_iter().peekable(),
//         functions: vec![],
//         statements: vec![],
//         inlined_statements: vec![],
//         counter: 0,
//         renamed_locals: HashMap::new()
//     };

//     let parsed = program.parse();

//     println!("{:?}", parsed);

//     let inlined = program.inline();

//     println!("{:?}", program.inlined_statements);

//     let mut symtab = compiler::symtab::SymbolTable {
//         statements: program.inlined_statements,
//         codegen: vec![],
//         offsets: HashMap::new(),
//         current: 0,
//         highwater: 0,
//         raw_prog: String::new()
//     };

//     let symtabe = symtab.symtab();

//     println!("{:?}", symtab.offsets);

//     symtab.codegen();

//     println!("{:?}", symtab.codegen);

//     symtab.macros();

//     println!("{:?}", symtab.raw_prog)
// }