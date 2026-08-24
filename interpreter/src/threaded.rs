use std::ops::Deref;

use crossbeam_channel::{Receiver, Sender, unbounded};

use crate::{InterpreterMode, Snapshot, interpreter::Interpreter, snapshot::InterpreterStatus, threaded::ThreadState::Paused};

pub enum Command {
    Step,
    Run,
    Pause,
    LoadProgram(String),
    SendInput(u8),
    QueueInputs(Vec<u8>),
}

#[derive(PartialEq)]
pub enum ThreadState {
    Running,
    Paused
}

pub struct Handler {
    snap: Sender<Snapshot>,
    cmd: Receiver<Command>,
    pub program: String,
    pub uncompressed_lengths: Vec<usize>,
    pub interpreter: Interpreter,
    pub state: ThreadState
}

impl Handler {
    fn new(cmd: Receiver<Command>, snap: Sender<Snapshot>, interpreter: Interpreter) -> Self {
        Self {
            snap,
            cmd,
            program: "".to_string(),
            uncompressed_lengths: vec![],
            interpreter,
            state: Paused
        }
    }

    pub(crate) fn handle_cmd(&mut self, cmd: Command) {
        match cmd {
            Command::Step => {
                self.interpreter.step();

                self.snap
                    .send(Snapshot::from(self.deref()))
                    .ok();
            }
            Command::Run => {
                if self.state == ThreadState::Paused {
                    self.state = ThreadState::Running
                }
            }
            Command::Pause => {
                if self.state == ThreadState::Running {
                    self.state = ThreadState::Paused
                }
            }
            Command::LoadProgram(program) => {
                self.uncompressed_lengths = self.interpreter.load_program(&program);
                self.program = program.clone();

                self.snap.send(Snapshot::from(self.deref())).ok();
            }
            Command::SendInput(uchar) => {
                
                self.interpreter.send_input(uchar);
                self.snap.send(Snapshot::from(self.deref())).ok();
            }
            Command::QueueInputs(items) => {
                self.interpreter.queue_inputs(items);

                self.snap.send(Snapshot::from(self.deref())).ok();
            }
        }
    }

    pub fn status(&self) -> InterpreterStatus {
        match (&self.state, self.interpreter.mode) {
            (_, InterpreterMode::Finished) => InterpreterStatus::Finished,

            (_, InterpreterMode::WaitingForInput) => {
                InterpreterStatus::WaitingForInput
            }

            (ThreadState::Paused, _) => InterpreterStatus::Paused,

            (ThreadState::Running, _) => InterpreterStatus::Running,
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

fn interpreter_thread(cmd_rx: Receiver<Command>, snap_tx: Sender<Snapshot>) {
    let interpreter = Interpreter::new();

    let mut handler = Handler::new(cmd_rx, snap_tx, interpreter);

    loop {
        if handler.state == ThreadState::Running {
            while let Ok(cmd) = handler.cmd.try_recv() {
                handler.handle_cmd(cmd);
            }

            for _ in 0..30_000_0 {
                if handler.interpreter.mode == InterpreterMode::Running {
                    handler.interpreter.step_inner();
                }
            }

            handler.snap.send(Snapshot::from(&handler)).ok();
        } else {
            let cmd = handler.cmd.recv().unwrap();
            handler.handle_cmd(cmd);
        }
    }
}
