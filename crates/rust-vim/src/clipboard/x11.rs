use super::{
    Clipboard, Duration, Event, Instant, IoError, Register, RequestId,
    codec::{self, Format},
};
use std::{
    collections::{HashMap, VecDeque},
    io,
    sync::mpsc,
    thread,
};
use x11rb::{
    COPY_DEPTH_FROM_PARENT, CURRENT_TIME, NONE,
    connection::{Connection as _, RequestConnection as _},
    protocol::{Event as XEvent, xproto::*},
    rust_connection::{DefaultStream, RustConnection},
    wrapper::ConnectionExt as _,
};

x11rb::atom_manager! { Atoms: AtomsCookie { CLIPBOARD, TARGETS, TIMESTAMP, UTF8_STRING, TEXT, _VIMENC_TEXT, _VIM_TEXT, INCR, RV_SELECTION, } }
fn error(e: impl std::fmt::Display) -> IoError {
    IoError(format!("X11クリップボード: {e}"))
}
struct Owned {
    request: RequestId,
    value: Register,
    time: u32,
}
struct Pending {
    request: RequestId,
    clipboard: Clipboard,
    window: Window,
    index: usize,
    bytes: Vec<u8>,
    incremental: bool,
    format: Format,
    deadline: Instant,
}
struct Transfer {
    window: Window,
    property: Atom,
    target: Atom,
    bytes: Vec<u8>,
    offset: usize,
    deadline: Instant,
}
pub(super) struct Connection {
    conn: RustConnection,
    window: Window,
    atoms: Atoms,
    owned: HashMap<Clipboard, Owned>,
    pending: Option<Pending>,
    outgoing: Vec<Transfer>,
    deferred: VecDeque<XEvent>,
    timeout: Duration,
}
impl Connection {
    pub(super) fn new(display: Option<&str>, timeout: Duration) -> Result<Self, IoError> {
        let (conn, screen) = if let Some(display) = display {
            // テスト用の隔離サーバーには認証ファイルを参照せず接続する。
            let number: u16 = display
                .strip_prefix(':')
                .ok_or_else(|| error("不正なdisplay"))?
                .parse()
                .map_err(error)?;
            let socket =
                std::os::unix::net::UnixStream::connect(format!("/tmp/.X11-unix/X{number}"))
                    .map_err(error)?;
            let (stream, _) = DefaultStream::from_unix_stream(socket).map_err(error)?;
            (
                RustConnection::connect_to_stream(stream, 0).map_err(error)?,
                0,
            )
        } else {
            x11rb::connect(None).map_err(error)?
        };
        let atoms = Atoms::new(&conn).map_err(error)?.reply().map_err(error)?;
        let window = make_window(&conn, screen)?;
        Ok(Self {
            conn,
            window,
            atoms,
            owned: HashMap::new(),
            pending: None,
            outgoing: Vec::new(),
            deferred: VecDeque::new(),
            timeout,
        })
    }
    fn selection(&self, clipboard: Clipboard) -> Atom {
        match clipboard {
            Clipboard::Clipboard => self.atoms.CLIPBOARD,
            Clipboard::Primary => AtomEnum::PRIMARY.into(),
        }
    }
    fn clipboard(&self, atom: Atom) -> Option<Clipboard> {
        if atom == self.atoms.CLIPBOARD {
            Some(Clipboard::Clipboard)
        } else if atom == u32::from(AtomEnum::PRIMARY) {
            Some(Clipboard::Primary)
        } else {
            None
        }
    }
    fn targets(&self) -> [Atom; 5] {
        [
            self.atoms._VIMENC_TEXT,
            self.atoms._VIM_TEXT,
            self.atoms.UTF8_STRING,
            self.atoms.TEXT,
            AtomEnum::STRING.into(),
        ]
    }
    fn format(&self, atom: Atom) -> Option<Format> {
        if atom == self.atoms._VIMENC_TEXT {
            Some(Format::VimEncoding)
        } else if atom == self.atoms._VIM_TEXT {
            Some(Format::Vim)
        } else if atom == self.atoms.UTF8_STRING
            || atom == self.atoms.TEXT
            || atom == u32::from(AtomEnum::STRING)
        {
            Some(Format::Utf8)
        } else {
            None
        }
    }
    pub(super) fn reading(&self) -> bool {
        self.pending.is_some()
    }
    fn server_time(&mut self) -> Result<u32, IoError> {
        self.conn
            .change_property8(
                PropMode::REPLACE,
                self.window,
                self.atoms.RV_SELECTION,
                AtomEnum::STRING,
                b"time",
            )
            .map_err(error)?
            .check()
            .map_err(error)?;
        let deadline = Instant::now() + self.timeout;
        while Instant::now() < deadline {
            if let Some(event) = self.conn.poll_for_event().map_err(error)? {
                if let XEvent::PropertyNotify(notify) = &event
                    && notify.window == self.window
                    && notify.atom == self.atoms.RV_SELECTION
                {
                    return Ok(notify.time);
                }
                self.deferred.push_back(event);
            } else {
                thread::sleep(Duration::from_millis(1));
            }
        }
        Err(error("所有権の時刻取得がタイムアウトしました"))
    }
    pub(super) fn write(
        &mut self,
        request: RequestId,
        clipboard: Clipboard,
        value: Register,
    ) -> Result<(), IoError> {
        let time = self.server_time()?;
        self.conn
            .set_selection_owner(self.window, self.selection(clipboard), time)
            .map_err(error)?
            .check()
            .map_err(error)?;
        let owner = self
            .conn
            .get_selection_owner(self.selection(clipboard))
            .map_err(error)?
            .reply()
            .map_err(error)?
            .owner;
        if owner != self.window {
            return Err(error("選択を所有できません"));
        }
        self.owned.insert(
            clipboard,
            Owned {
                request,
                value,
                time,
            },
        );
        Ok(())
    }
    pub(super) fn read(
        &mut self,
        request: RequestId,
        clipboard: Clipboard,
        events: &mpsc::Sender<io::Result<Event>>,
    ) -> Result<(), IoError> {
        let owner = self
            .conn
            .get_selection_owner(self.selection(clipboard))
            .map_err(error)?
            .reply()
            .map_err(error)?
            .owner;
        if owner == self.window
            && let Some(owned) = self.owned.get(&clipboard)
        {
            let _ = events.send(Ok(Event::ClipboardRead {
                request,
                result: Ok(owned.value.clone()),
            }));
            return Ok(());
        }
        if owner == NONE {
            return Err(error("クリップボードは空です"));
        }
        let window = make_window(&self.conn, 0)?;
        self.pending = Some(Pending {
            request,
            clipboard,
            window,
            index: 0,
            bytes: Vec::new(),
            incremental: false,
            format: Format::VimEncoding,
            deadline: Instant::now() + self.timeout,
        });
        if let Err(error) = self.convert() {
            let pending = self.pending.take().unwrap();
            let _ = self.conn.destroy_window(pending.window);
            return Err(error);
        }
        Ok(())
    }
    fn convert(&self) -> Result<(), IoError> {
        let pending = self.pending.as_ref().unwrap();
        self.conn
            .convert_selection(
                pending.window,
                self.selection(pending.clipboard),
                self.targets()[pending.index],
                self.atoms.RV_SELECTION,
                CURRENT_TIME,
            )
            .map_err(error)?
            .check()
            .map_err(error)?;
        self.conn.flush().map_err(error)
    }
    fn finish(
        &mut self,
        result: Result<Register, IoError>,
        events: &mpsc::Sender<io::Result<Event>>,
    ) {
        let pending = self.pending.take().unwrap();
        let result = match self.conn.destroy_window(pending.window) {
            Ok(_) => result,
            Err(e) => Err(error(e)),
        };
        let _ = events.send(Ok(Event::ClipboardRead {
            request: pending.request,
            result,
        }));
    }
    fn next_target(&mut self, events: &mpsc::Sender<io::Result<Event>>) -> Result<(), IoError> {
        let pending = self.pending.as_mut().unwrap();
        pending.index += 1;
        if pending.index == self.targets().len() {
            self.finish(Err(error("対応するテキスト形式がありません")), events);
            Ok(())
        } else {
            self.convert()
        }
    }
    pub(super) fn poll(&mut self, events: &mpsc::Sender<io::Result<Event>>) -> Result<(), IoError> {
        loop {
            let event = match self.deferred.pop_front() {
                Some(event) => Some(event),
                None => self.conn.poll_for_event().map_err(error)?,
            };
            let Some(event) = event else {
                break;
            };
            match event {
                XEvent::SelectionRequest(request) => self.serve(request)?,
                XEvent::SelectionClear(clear) => {
                    if let Some(clipboard) = self.clipboard(clear.selection) {
                        let owner = self
                            .conn
                            .get_selection_owner(clear.selection)
                            .map_err(error)?
                            .reply()
                            .map_err(error)?
                            .owner;
                        if owner != self.window
                            && let Some(value) = self.owned.remove(&clipboard)
                        {
                            let _ = events.send(Ok(Event::ClipboardLost {
                                request: value.request,
                                clipboard,
                            }));
                        }
                    }
                }
                XEvent::SelectionNotify(notify) => {
                    if self.pending.as_ref().is_some_and(|p| {
                        p.window == notify.requestor && self.targets()[p.index] == notify.target
                    }) {
                        if notify.property == NONE {
                            self.next_target(events)?;
                        } else if notify.property == self.atoms.RV_SELECTION {
                            self.receive(false, events)?;
                        }
                    }
                }
                XEvent::PropertyNotify(notify) => {
                    if notify.state == Property::DELETE {
                        self.send_chunk(notify.window, notify.atom)?;
                    } else if self
                        .pending
                        .as_ref()
                        .is_some_and(|p| p.window == notify.window && p.incremental)
                        && notify.atom == self.atoms.RV_SELECTION
                    {
                        self.receive(true, events)?;
                    }
                }
                XEvent::Error(e) => return Err(error(format!("{e:?}"))),
                _ => {}
            }
        }
        if self
            .pending
            .as_ref()
            .is_some_and(|pending| pending.deadline <= Instant::now())
        {
            self.finish(Err(error("読み取りがタイムアウトしました")), events);
        }
        self.outgoing
            .retain(|transfer| transfer.deadline > Instant::now());
        self.conn.flush().map_err(error)
    }
    fn receive(
        &mut self,
        chunk: bool,
        events: &mpsc::Sender<io::Result<Event>>,
    ) -> Result<(), IoError> {
        let pending = self.pending.as_ref().unwrap();
        let reply = self
            .conn
            .get_property(
                true,
                pending.window,
                self.atoms.RV_SELECTION,
                AtomEnum::ANY,
                0,
                u32::MAX,
            )
            .map_err(error)?
            .reply()
            .map_err(error)?;
        if !chunk && reply.type_ == self.atoms.INCR {
            self.pending.as_mut().unwrap().incremental = true;
            return Ok(());
        }
        let Some(format) = self.format(reply.type_) else {
            self.finish(Err(error("不正な転送形式です")), events);
            return Ok(());
        };
        if reply.format != 8 {
            self.finish(Err(error("不正なテキスト転送です")), events);
            return Ok(());
        }
        let pending = self.pending.as_mut().unwrap();
        pending.deadline = Instant::now() + self.timeout;
        if chunk {
            if reply.value.is_empty() {
                let result = codec::decode(&pending.bytes, pending.format);
                self.finish(result, events);
            } else {
                pending.bytes.extend_from_slice(&reply.value);
            }
        } else {
            pending.format = format;
            let result = codec::decode(&reply.value, format);
            if result.is_err() {
                self.next_target(events)?;
            } else {
                self.finish(result, events);
            }
        }
        // 最初のINCRの通知には形式がなく、最初のチャンクで確定する。
        if chunk && let Some(pending) = self.pending.as_mut() {
            pending.format = format;
        }
        Ok(())
    }
    fn serve(&mut self, request: SelectionRequestEvent) -> Result<(), IoError> {
        let property = if request.property == NONE {
            request.target
        } else {
            request.property
        };
        let mut accepted = false;
        if let Some(owned) = self
            .clipboard(request.selection)
            .and_then(|clipboard| self.owned.get(&clipboard))
        {
            if request.target == self.atoms.TARGETS {
                let mut targets = self.targets().to_vec();
                targets.extend([self.atoms.TARGETS, self.atoms.TIMESTAMP]);
                if !client(
                    self.conn
                        .change_property32(
                            PropMode::REPLACE,
                            request.requestor,
                            property,
                            AtomEnum::ATOM,
                            &targets,
                        )
                        .map_err(error)?
                        .check(),
                )? {
                    return Ok(());
                }
                accepted = true;
            } else if request.target == self.atoms.TIMESTAMP {
                if !client(
                    self.conn
                        .change_property32(
                            PropMode::REPLACE,
                            request.requestor,
                            property,
                            AtomEnum::INTEGER,
                            &[owned.time],
                        )
                        .map_err(error)?
                        .check(),
                )? {
                    return Ok(());
                }
                accepted = true;
            } else if let Some(format) = self.format(request.target) {
                let bytes = codec::encode(&owned.value, format);
                let target = if request.target == self.atoms.TEXT {
                    self.atoms.UTF8_STRING
                } else {
                    request.target
                };
                if bytes.len() <= self.chunk_size() {
                    if !client(
                        self.conn
                            .change_property8(
                                PropMode::REPLACE,
                                request.requestor,
                                property,
                                target,
                                &bytes,
                            )
                            .map_err(error)?
                            .check(),
                    )? {
                        return Ok(());
                    }
                } else {
                    if !client(
                        self.conn
                            .change_window_attributes(
                                request.requestor,
                                &ChangeWindowAttributesAux::new()
                                    .event_mask(EventMask::PROPERTY_CHANGE),
                            )
                            .map_err(error)?
                            .check(),
                    )? {
                        return Ok(());
                    }
                    if !client(
                        self.conn
                            .change_property32(
                                PropMode::REPLACE,
                                request.requestor,
                                property,
                                self.atoms.INCR,
                                &[u32::try_from(bytes.len()).map_err(error)?],
                            )
                            .map_err(error)?
                            .check(),
                    )? {
                        return Ok(());
                    }
                    self.outgoing.push(Transfer {
                        window: request.requestor,
                        property,
                        target,
                        bytes,
                        offset: 0,
                        deadline: Instant::now() + self.timeout,
                    });
                }
                accepted = true;
            }
        }
        let notify = SelectionNotifyEvent {
            response_type: SELECTION_NOTIFY_EVENT,
            sequence: 0,
            time: request.time,
            requestor: request.requestor,
            selection: request.selection,
            target: request.target,
            property: if accepted { property } else { NONE },
        };
        if !client(
            self.conn
                .send_event(false, request.requestor, EventMask::NO_EVENT, notify)
                .map_err(error)?
                .check(),
        )? {
            return Ok(());
        }
        Ok(())
    }
    fn chunk_size(&self) -> usize {
        65536.min(self.conn.maximum_request_bytes().saturating_sub(128))
    }
    fn send_chunk(&mut self, window: Window, property: Atom) -> Result<(), IoError> {
        let Some(index) = self
            .outgoing
            .iter()
            .position(|t| t.window == window && t.property == property)
        else {
            return Ok(());
        };
        let size = self.chunk_size();
        let transfer = &mut self.outgoing[index];
        let end = (transfer.offset + size).min(transfer.bytes.len());
        if !client(
            self.conn
                .change_property8(
                    PropMode::REPLACE,
                    window,
                    property,
                    transfer.target,
                    &transfer.bytes[transfer.offset..end],
                )
                .map_err(error)?
                .check(),
        )? {
            self.outgoing.remove(index);
            return Ok(());
        }
        if transfer.offset == end {
            self.outgoing.remove(index);
        } else {
            transfer.offset = end;
            transfer.deadline = Instant::now() + self.timeout;
        }
        Ok(())
    }
    pub(super) fn fail(&mut self, error: IoError, events: &mpsc::Sender<io::Result<Event>>) {
        if self.pending.is_some() {
            self.finish(Err(error), events);
        }
        for (clipboard, owned) in self.owned.drain() {
            let _ = events.send(Ok(Event::ClipboardLost {
                request: owned.request,
                clipboard,
            }));
        }
    }
}
fn make_window(conn: &RustConnection, screen: usize) -> Result<Window, IoError> {
    let window = conn.generate_id().map_err(error)?;
    conn.create_window(
        COPY_DEPTH_FROM_PARENT,
        window,
        conn.setup().roots[screen].root,
        0,
        0,
        1,
        1,
        0,
        WindowClass::INPUT_OUTPUT,
        0,
        &CreateWindowAux::new().event_mask(EventMask::PROPERTY_CHANGE),
    )
    .map_err(error)?
    .check()
    .map_err(error)?;
    Ok(window)
}

// 読み手が要求用ウィンドウを破棄した場合は、その転送だけを取消す。
fn client(result: Result<(), x11rb::errors::ReplyError>) -> Result<bool, IoError> {
    match result {
        Ok(()) => Ok(true),
        Err(x11rb::errors::ReplyError::X11Error(e))
            if e.error_kind == x11rb::protocol::ErrorKind::Window =>
        {
            Ok(false)
        }
        Err(e) => Err(error(e)),
    }
}
