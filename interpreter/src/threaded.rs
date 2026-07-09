pub struct ThreadedInterpreter {}

impl ThreadedInterpreter {
    pub fn new() -> (Sender<Command>, Receiver<Snapshot>) {
        let (cmd_tx, cmd_rx) = unbounded::<Command>();
        let (snap_tx, snap_rx) = unbounded::<Snapshot>();

        let _ = std::thread::spawn(move || {
            interpreter_thread(cmd_rx, snap_tx);
        });

        (cmd_tx, snap_rx)
    }
}