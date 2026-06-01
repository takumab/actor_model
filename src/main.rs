use std::sync::mpsc;
use std::sync::mpsc::{Receiver, SyncSender};
use std::thread;

enum Msg {
    Increment,
    Get(SyncSender<u64>)
}

struct CounterActor {
    receiver: Receiver<Msg>,
    count: u64
}

impl CounterActor {
    fn run(mut self)  {
        while let Ok(msg) = self.receiver.recv() {
            match msg {
                Msg::Increment => self.count += 1,
                Msg::Get(reply) => { let _ = reply.send(self.count); }
            }
        }

    }
}

fn main() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(|| CounterActor { receiver: rx, count: 0 }.run());

    tx.send(Msg::Increment).unwrap();

    let (reply_tx, reply_rx) = mpsc::sync_channel(1);
    tx.send(Msg::Get(reply_tx)).unwrap();
    println!("Count: {}", reply_rx.recv().unwrap()); // 1
}
