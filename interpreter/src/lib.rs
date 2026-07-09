mod interpreter;
mod snapshot;
mod parser;
mod threaded;

use crossbeam_channel::{Receiver, Sender, unbounded};
use interpreter::{Interpreter};
pub use snapshot::Snapshot;
pub use interpreter::InterpreterMode;

pub enum Command {
    Step,
    Run,
    Pause,
    LoadProgram(String),
    SendInput(u8),
    QueueInputs(Vec<u8>),
}

fn interpreter_thread(cmd_rx: Receiver<Command>, snap_tx: Sender<Snapshot>) {
    let mut interpreter = Interpreter::new();

    loop {
        if interpreter.mode == InterpreterMode::Run {
            while let Ok(cmd) = cmd_rx.try_recv() {
                interpreter.handle_cmd(cmd, &snap_tx);
            }

            for _ in 0..30_000_000 {
                interpreter.step();
            }

            snap_tx.send(Snapshot::from(&interpreter)).ok();
        } else {
            let cmd = cmd_rx.recv().unwrap();
            interpreter.handle_cmd(cmd, &snap_tx);
        }
    }
}

pub fn new() -> (Sender<Command>, Receiver<Snapshot>) {
    let (cmd_tx, cmd_rx) = unbounded::<Command>();
    let (snap_tx, snap_rx) = unbounded::<Snapshot>();

    let _ = std::thread::spawn(move || {
        interpreter_thread(cmd_rx, snap_tx);
    });

    (cmd_tx, snap_rx)
}

#[cfg(feature = "bench-internals")]
pub mod bench {
    use crate::InterpreterMode;

    pub struct BenchInterpreter(pub(crate) crate::interpreter::Interpreter);

    impl BenchInterpreter {
        pub fn new() -> Self {
            Self(crate::interpreter::Interpreter::new())
        }

        pub fn load(&mut self, program: String) {
            (self.0.parsed_program, self.0.movetable) = crate::parser::parse(program);
            self.0.mode = InterpreterMode::Step;
        }
    }
}