use std::{fs, io};
use compiler::Compiler;
use crossterm::{event::{self, Event, KeyCode, KeyEventKind}, execute, terminal::{EnterAlternateScreen, LeaveAlternateScreen}};
use interpreter::{InterpreterStatus, Snapshot, threaded::{self, Command}};
use ratatui::{Terminal, backend::CrosstermBackend};

mod draw;

fn main() -> io::Result<()> {
    let program = fs::read_to_string("compiler/tests/full.bs").unwrap();

    let mut compiler = Compiler::new(program);

    let program = compiler.compile();

    crossterm::terminal::enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;

    let (int_send, int_rec) = threaded::new();

    let mut init_snapshot: Option<Snapshot> = None;

    int_send.send(Command::LoadProgram(program)).ok();
  
    while init_snapshot == None {
        while let Ok(new_snapshot) = int_rec.try_recv() {
            init_snapshot = Some(new_snapshot);
        };
    }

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