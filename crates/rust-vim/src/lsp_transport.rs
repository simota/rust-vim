use rv_core::{LspMessage, LspRequest};
use rv_engine::Event;
use rv_lsp::{Action, Client};
use serde_json::Value;
use std::{
    ffi::OsStr,
    io::{self, BufRead, BufReader, Read, Write},
    os::unix::process::CommandExt,
    path::Path,
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex, mpsc},
    thread,
    time::{Duration, Instant},
};

const MAX_HEADER: usize = 8 * 1024;
const MAX_MESSAGE: usize = 32 * 1024 * 1024;
const SHUTDOWN_WAIT: Duration = Duration::from_millis(750);

enum Job {
    Request(LspRequest),
    Message(Value),
    Failed(String),
    Eof,
}

pub(crate) struct Server {
    requests: mpsc::Sender<Job>,
    completed: mpsc::Receiver<()>,
    child: Arc<Mutex<Child>>,
    worker: Option<thread::JoinHandle<()>>,
}

impl Server {
    pub(crate) fn spawn(
        program: &OsStr,
        workspace: Option<&Path>,
        events: mpsc::Sender<io::Result<Event>>,
    ) -> io::Result<Self> {
        let mut command = Command::new(program);
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .process_group(0);
        if let Some(path) = workspace {
            command.current_dir(path);
        }
        let mut child = command.spawn()?;
        let stdin = child.stdin.take().expect("piped LSP stdin");
        let stdout = child.stdout.take().expect("piped LSP stdout");
        let child = Arc::new(Mutex::new(child));
        let (requests, jobs) = mpsc::channel();
        let receive = requests.clone();
        let (finished, completed) = mpsc::channel();
        let reader = thread::spawn(move || {
            let mut input = BufReader::new(stdout);
            loop {
                match read_message(&mut input) {
                    Ok(Some(message)) => {
                        if receive.send(Job::Message(message)).is_err() {
                            return;
                        }
                    }
                    Ok(None) => {
                        let _ = receive.send(Job::Eof);
                        return;
                    }
                    Err(error) => {
                        let _ = receive.send(Job::Failed(error.to_string()));
                        return;
                    }
                }
            }
        });

        let workspace_uri = workspace.and_then(rv_core::file_uri);
        let worker_child = child.clone();
        let worker = thread::spawn(move || {
            if let Err(error) = run(stdin, jobs, workspace_uri.as_deref(), &events) {
                report(&events, error.to_string());
            }
            stop_child(&worker_child);
            if reader.is_finished() {
                let _ = reader.join();
            }
            let _ = finished.send(());
        });
        Ok(Self {
            requests,
            completed,
            child,
            worker: Some(worker),
        })
    }

    pub(crate) fn submit(&self, request: LspRequest) {
        let _ = self.requests.send(Job::Request(request));
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.submit(LspRequest::Shutdown);
        if self.completed.recv_timeout(SHUTDOWN_WAIT).is_err() {
            kill_process(&mut self.child.lock().expect("LSP child"));
        }
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn report(events: &mpsc::Sender<io::Result<Event>>, message: String) {
    let _ = events.send(Ok(Event::Lsp(LspMessage::Error { message })));
}

fn stop_child(child: &Mutex<Child>) {
    let deadline = Instant::now() + Duration::from_millis(100);
    loop {
        {
            let mut child = child.lock().expect("LSP child");
            if child.try_wait().ok().flatten().is_some() {
                return;
            }
            if Instant::now() >= deadline {
                kill_process(&mut child);
                let _ = child.wait();
                return;
            }
        }
        thread::sleep(Duration::from_millis(5));
    }
}

fn kill_process(child: &mut Child) {
    if let Ok(raw) = i32::try_from(child.id())
        && let Some(group) = rustix::process::Pid::from_raw(raw)
    {
        let _ = rustix::process::kill_process_group(group, rustix::process::Signal::KILL);
    }
    let _ = child.kill();
}

fn run(
    mut output: impl Write,
    jobs: mpsc::Receiver<Job>,
    root: Option<&str>,
    events: &mpsc::Sender<io::Result<Event>>,
) -> io::Result<()> {
    let mut client = Client::default();
    write_message(&mut output, &client.start(root).expect("new LSP client"))?;
    let mut closing = false;
    loop {
        let job = if closing {
            jobs.recv_timeout(Duration::from_millis(500)).ok()
        } else {
            jobs.recv().ok()
        };
        let actions = match job {
            Some(Job::Message(value)) => client.receive(value),
            Some(Job::Request(request)) => {
                closing |= request == LspRequest::Shutdown;
                client.request(request)
            }
            Some(Job::Failed(error)) => return Err(io::Error::other(error)),
            Some(Job::Eof) if !closing => {
                return Err(io::Error::other("LSP server closed its output"));
            }
            Some(Job::Eof) | None => return Ok(()),
        };
        for action in actions {
            match action {
                Action::Send(message) => write_message(&mut output, &message)?,
                Action::Event(message) => {
                    if events.send(Ok(Event::Lsp(message))).is_err() {
                        return Ok(());
                    }
                }
                Action::Exit => return Ok(()),
            }
        }
    }
}

fn invalid_frame(reason: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason)
}

fn read_message(input: &mut impl BufRead) -> io::Result<Option<Value>> {
    let mut length = None;
    let mut remaining = MAX_HEADER;
    let mut line = Vec::new();
    loop {
        line.clear();
        let read = input.take(remaining as u64).read_until(b'\n', &mut line)?;
        if read == 0 && remaining == MAX_HEADER {
            return Ok(None);
        }
        remaining -= read;
        let Some(header) = line.strip_suffix(b"\r\n") else {
            return Err(invalid_frame("invalid or oversized LSP header"));
        };
        if header.is_empty() {
            break;
        }
        let header = std::str::from_utf8(header).map_err(io::Error::other)?;
        let (name, value) = header
            .split_once(':')
            .ok_or_else(|| invalid_frame("invalid LSP header"))?;
        if name.eq_ignore_ascii_case("Content-Length") {
            let value = value
                .trim()
                .parse::<usize>()
                .ok()
                .filter(|&size| size != 0 && size <= MAX_MESSAGE)
                .ok_or_else(|| invalid_frame("invalid LSP content length"))?;
            if length.replace(value).is_some() {
                return Err(invalid_frame("duplicate LSP content length"));
            }
        }
    }
    let length = length.ok_or_else(|| invalid_frame("missing LSP content length"))?;
    let mut bytes = vec![0; length];
    input.read_exact(&mut bytes)?;
    let message = serde_json::from_slice(&bytes)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    Ok(Some(message))
}

fn write_message(output: &mut impl Write, message: &Value) -> io::Result<()> {
    let data = serde_json::to_vec(message).map_err(io::Error::other)?;
    write!(output, "Content-Length: {}\r\n\r\n", data.len())?;
    output.write_all(&data)?;
    output.flush()
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::io::Cursor;

    #[test]
    fn frames_roundtrip_utf8_and_multiple_messages() {
        let request = json!({"jsonrpc":"2.0","id":1,"result":"日本😀"});
        let response = json!({"jsonrpc":"2.0","method":"exit"});
        let mut bytes = Vec::new();
        write_message(&mut bytes, &request).unwrap();
        write_message(&mut bytes, &response).unwrap();
        let mut input = Cursor::new(bytes);
        assert_eq!(read_message(&mut input).unwrap(), Some(request));
        assert_eq!(read_message(&mut input).unwrap(), Some(response));
        assert_eq!(read_message(&mut input).unwrap(), None);
    }

    #[test]
    fn bad_or_truncated_frames_are_rejected() {
        for frame in [
            &b"Content-Type: application/vscode-jsonrpc; charset=utf-8\r\n\r\n{}"[..],
            b"Content-Length: 5\r\n\r\n{}",
            b"Content-Length: 2\r\nContent-Length: 2\r\n\r\n{}",
            b"Content-Length: 999999999\r\n\r\n",
        ] {
            assert!(read_message(&mut Cursor::new(frame)).is_err());
        }
    }
}
