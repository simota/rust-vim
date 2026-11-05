//! X11の選択所有と転送を専用ワーカーで処理する。
mod codec;
mod x11;
use rv_core::IoError;
use rv_engine::{Clipboard, Effect, Event, Register, RequestId};
use std::{
    collections::VecDeque,
    io,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

pub struct ClipboardService {
    sender: Option<mpsc::Sender<Effect>>,
    worker: Option<thread::JoinHandle<()>>,
}
impl ClipboardService {
    pub fn new(events: mpsc::Sender<io::Result<Event>>) -> Self {
        Self::start(None, events, Duration::from_secs(3))
    }
    fn start(
        display: Option<String>,
        events: mpsc::Sender<io::Result<Event>>,
        timeout: Duration,
    ) -> Self {
        let (sender, receiver) = mpsc::channel();
        let worker = thread::spawn(move || run(display, receiver, events, timeout));
        Self {
            sender: Some(sender),
            worker: Some(worker),
        }
    }
    pub fn sender(&self) -> &mpsc::Sender<Effect> {
        self.sender.as_ref().expect("live service")
    }
    pub fn submit(&self, effect: Effect) {
        self.sender
            .as_ref()
            .expect("live service")
            .send(effect)
            .expect("clipboard worker");
    }
}
impl Drop for ClipboardService {
    fn drop(&mut self) {
        self.sender.take();
        if let Some(worker) = self.worker.take()
            && let Err(error) = worker.join()
            && !thread::panicking()
        {
            std::panic::resume_unwind(error);
        }
    }
}
fn run(
    display: Option<String>,
    receiver: mpsc::Receiver<Effect>,
    events: mpsc::Sender<io::Result<Event>>,
    timeout: Duration,
) {
    let mut connection: Option<x11::Connection> = None;
    let mut queue = VecDeque::new();
    let mut disconnected = false;
    loop {
        loop {
            match receiver.try_recv() {
                Ok(effect) => queue.push_back(effect),
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    disconnected = true;
                    break;
                }
            }
        }
        if connection.is_none() && queue.is_empty() {
            match receiver.recv() {
                Ok(effect) => queue.push_back(effect),
                Err(_) => return,
            }
        }
        if let Some(current) = connection.as_mut()
            && let Err(error) = current.poll(&events)
        {
            current.fail(error, &events);
            connection = None;
        }
        while connection.as_ref().is_none_or(|c| !c.reading()) {
            let Some(effect) = queue.pop_front() else {
                break;
            };
            if connection.is_none() {
                match x11::Connection::new(display.as_deref(), timeout) {
                    Ok(value) => connection = Some(value),
                    Err(error) => {
                        send_failure(effect, error, &events);
                        continue;
                    }
                }
            }
            let current = connection.as_mut().unwrap();
            match effect {
                Effect::ReadClipboard { request, clipboard } => {
                    if let Err(error) = current.read(request, clipboard, &events) {
                        let _ = events.send(Ok(Event::ClipboardRead {
                            request,
                            result: Err(error),
                        }));
                    }
                }
                Effect::SetClipboard {
                    request,
                    clipboard,
                    value,
                } => {
                    let result = current.write(request, clipboard, value);
                    let _ = events.send(Ok(Event::ClipboardWritten { request, result }));
                }
                _ => unreachable!("clipboard effects only"),
            }
        }
        if disconnected && queue.is_empty() && connection.as_ref().is_none_or(|c| !c.reading()) {
            return;
        }
        thread::sleep(Duration::from_millis(2));
    }
}
fn send_failure(effect: Effect, error: IoError, events: &mpsc::Sender<io::Result<Event>>) {
    let event = match effect {
        Effect::ReadClipboard { request, .. } => Event::ClipboardRead {
            request,
            result: Err(error),
        },
        Effect::SetClipboard { request, .. } => Event::ClipboardWritten {
            request,
            result: Err(error),
        },
        _ => unreachable!("clipboard effects only"),
    };
    let _ = events.send(Ok(event));
}
#[cfg(test)]
mod tests;
