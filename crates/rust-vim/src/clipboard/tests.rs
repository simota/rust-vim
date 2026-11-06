use super::*;
use rv_engine::RegisterKind;
use std::{
    io::{BufRead, BufReader},
    process::{Child, Command, Stdio},
};
struct Server {
    child: Child,
    display: String,
}
impl Server {
    fn new() -> Self {
        let mut child = Command::new("Xvfb")
            .args(["-displayfd", "1", "-nolisten", "tcp", "-ac"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let mut display = String::new();
        BufReader::new(child.stdout.take().unwrap())
            .read_line(&mut display)
            .unwrap();
        assert!(!display.is_empty());
        Self {
            child,
            display: format!(":{}", display.trim()),
        }
    }
    fn service(&self) -> (ClipboardService, mpsc::Receiver<io::Result<Event>>) {
        let (sender, receiver) = mpsc::channel();
        (
            ClipboardService::start(
                Some(self.display.clone()),
                sender,
                Duration::from_millis(300),
            ),
            receiver,
        )
    }
}
impl Drop for Server {
    fn drop(&mut self) {
        self.child.kill().unwrap();
        self.child.wait().unwrap();
    }
}
fn value(text: &str, kind: RegisterKind) -> Register {
    Register {
        text: text.into(),
        kind,
    }
}
fn event(receiver: &mpsc::Receiver<io::Result<Event>>) -> Event {
    receiver
        .recv_timeout(Duration::from_secs(4))
        .unwrap()
        .unwrap()
}
fn write(
    service: &ClipboardService,
    receiver: &mpsc::Receiver<io::Result<Event>>,
    id: u64,
    clipboard: Clipboard,
    value: Register,
) {
    service.submit(Effect::SetClipboard {
        request: RequestId(id),
        clipboard,
        value,
    });
    assert_eq!(
        event(receiver),
        Event::ClipboardWritten {
            request: RequestId(id),
            result: Ok(())
        }
    );
}
fn read(
    service: &ClipboardService,
    receiver: &mpsc::Receiver<io::Result<Event>>,
    id: u64,
    clipboard: Clipboard,
) -> Register {
    service.submit(Effect::ReadClipboard {
        request: RequestId(id),
        clipboard,
    });
    let Event::ClipboardRead { request, result } = event(receiver) else {
        panic!()
    };
    assert_eq!(request, RequestId(id));
    result.unwrap()
}
#[test]
fn selections_are_independent_and_self_owned_block_width_is_preserved() {
    let server = Server::new();
    let (service, rx) = server.service();
    let block = value("AA\nB", RegisterKind::Blockwise { width: 7 });
    write(&service, &rx, 1, Clipboard::Clipboard, block.clone());
    let line = value("primary\n", RegisterKind::Linewise);
    write(&service, &rx, 2, Clipboard::Primary, line.clone());
    assert_eq!(read(&service, &rx, 3, Clipboard::Clipboard), block);
    assert_eq!(read(&service, &rx, 4, Clipboard::Primary), line);
}
#[test]
fn foreign_typed_values_follow_vims_inferred_width_and_trailing_line_rules() {
    let server = Server::new();
    let (owner, out) = server.service();
    let (reader, input) = server.service();
    for (id, sent, expected) in [
        (
            1,
            value("X\n", RegisterKind::Charwise),
            value("X\n", RegisterKind::Charwise),
        ),
        (
            2,
            value("X\n", RegisterKind::Linewise),
            value("X\n", RegisterKind::Linewise),
        ),
        (
            3,
            value("AA\nB\n", RegisterKind::Blockwise { width: 7 }),
            value("AA\nB\n", RegisterKind::Blockwise { width: 2 }),
        ),
        (
            4,
            value("日\ne\u{301}", RegisterKind::Blockwise { width: 20 }),
            value("日\ne\u{301}", RegisterKind::Blockwise { width: 10 }),
        ),
    ] {
        write(&owner, &out, id, Clipboard::Clipboard, sent);
        assert_eq!(read(&reader, &input, id, Clipboard::Clipboard), expected);
    }
}
#[test]
fn large_values_transfer_in_chunks_and_ownership_loss_carries_the_write_id() {
    let server = Server::new();
    let (first, a) = server.service();
    let (second, b) = server.service();
    let large = value(&"日本Z".repeat(150_000), RegisterKind::Charwise);
    write(&first, &a, 11, Clipboard::Clipboard, large.clone());
    assert_eq!(read(&second, &b, 12, Clipboard::Clipboard), large);
    write(
        &second,
        &b,
        13,
        Clipboard::Clipboard,
        value("new", RegisterKind::Charwise),
    );
    assert_eq!(
        event(&a),
        Event::ClipboardLost {
            request: RequestId(11),
            clipboard: Clipboard::Clipboard
        }
    );
    assert_eq!(
        read(&first, &a, 14, Clipboard::Clipboard),
        value("new", RegisterKind::Charwise)
    );
}
#[test]
fn invalid_display_returns_errors_without_using_the_desktop() {
    let (sender, rx) = mpsc::channel();
    let service =
        ClipboardService::start(Some(":65534".into()), sender, Duration::from_millis(100));
    service.submit(Effect::ReadClipboard {
        request: RequestId(1),
        clipboard: Clipboard::Primary,
    });
    assert!(matches!(
        event(&rx),
        Event::ClipboardRead {
            request: RequestId(1),
            result: Err(_)
        }
    ));
}
fn raw_owner(server: &Server) -> (x11rb::rust_connection::RustConnection, u32, u32) {
    use x11rb::{
        connection::Connection as _,
        protocol::xproto::*,
        rust_connection::{DefaultStream, RustConnection},
    };
    let number = server.display.trim_start_matches(':');
    let socket =
        std::os::unix::net::UnixStream::connect(format!("/tmp/.X11-unix/X{number}")).unwrap();
    let (stream, _) = DefaultStream::from_unix_stream(socket).unwrap();
    let conn = RustConnection::connect_to_stream(stream, 0).unwrap();
    let window = conn.generate_id().unwrap();
    conn.create_window(
        0,
        window,
        conn.setup().roots[0].root,
        0,
        0,
        1,
        1,
        0,
        WindowClass::INPUT_OUTPUT,
        0,
        &CreateWindowAux::new().event_mask(EventMask::PROPERTY_CHANGE),
    )
    .unwrap()
    .check()
    .unwrap();
    let selection = conn
        .intern_atom(false, b"CLIPBOARD")
        .unwrap()
        .reply()
        .unwrap()
        .atom;
    (conn, window, selection)
}
#[test]
fn an_unresponsive_owner_times_out_and_later_requests_still_work() {
    use x11rb::protocol::xproto::ConnectionExt as _;
    let server = Server::new();
    let (holder, window, selection) = raw_owner(&server);
    holder
        .set_selection_owner(window, selection, 0u32)
        .unwrap()
        .check()
        .unwrap();
    let (service, rx) = server.service();
    service.submit(Effect::ReadClipboard {
        request: RequestId(1),
        clipboard: Clipboard::Clipboard,
    });
    let Event::ClipboardRead {
        request,
        result: Err(error),
    } = event(&rx)
    else {
        panic!()
    };
    assert_eq!(request, RequestId(1));
    assert!(error.0.contains("タイムアウト"));
    write(
        &service,
        &rx,
        2,
        Clipboard::Clipboard,
        value("recovered", RegisterKind::Charwise),
    );
    assert_eq!(
        read(&service, &rx, 3, Clipboard::Clipboard),
        value("recovered", RegisterKind::Charwise)
    );
}
#[test]
fn a_cancelled_incremental_reader_does_not_destroy_selection_ownership() {
    use x11rb::{
        connection::Connection as _,
        protocol::{Event as XEvent, xproto::*},
    };
    let server = Server::new();
    let (service, rx) = server.service();
    let large = value(&"Q".repeat(1_048_576), RegisterKind::Charwise);
    write(&service, &rx, 1, Clipboard::Clipboard, large.clone());
    let (client, window, selection) = raw_owner(&server);
    let utf8 = client
        .intern_atom(false, b"UTF8_STRING")
        .unwrap()
        .reply()
        .unwrap()
        .atom;
    let property = u32::from(AtomEnum::STRING);
    client
        .convert_selection(window, selection, utf8, property, 0u32)
        .unwrap()
        .check()
        .unwrap();
    loop {
        if matches!(client.wait_for_event().unwrap(), XEvent::SelectionNotify(_)) {
            break;
        }
    }
    let transfer = client
        .get_property(false, window, property, AtomEnum::ANY, 0, u32::MAX)
        .unwrap()
        .reply()
        .unwrap();
    assert_eq!(
        transfer.type_,
        client
            .intern_atom(false, b"INCR")
            .unwrap()
            .reply()
            .unwrap()
            .atom
    );
    client.delete_property(window, property).unwrap();
    client.destroy_window(window).unwrap().check().unwrap();
    std::thread::sleep(Duration::from_millis(30));
    assert_eq!(read(&service, &rx, 2, Clipboard::Clipboard), large);
}
#[test]
fn typed_utf8_preserves_a_literal_bom_and_cp932_uses_its_declared_encoding() {
    use super::codec::{Format, decode};
    assert_eq!(
        decode(b"\0utf-8\0\xef\xbb\xbfX", Format::VimEncoding).unwrap(),
        value("\u{feff}X", RegisterKind::Charwise)
    );
    assert_eq!(
        decode(b"\0cp932\0\x93\xfa\x96\x7b", Format::VimEncoding).unwrap(),
        value("日本", RegisterKind::Charwise)
    );
    for bytes in [b"".as_slice(), b"\x03utf-8\0X", b"\0no-such-encoding\0X"] {
        assert!(decode(bytes, Format::VimEncoding).is_err());
    }
}

#[test]
fn raw_utf8_clipboard_payloads_preserve_vims_byte_strings() {
    use super::codec::{Format, decode, encode};
    for (format, wire, body) in [
        (Format::Utf8, b"\x80kb".as_slice(), b"\x80kb".as_slice()),
        (Format::VimEncoding, b"\0utf-8\0\x80kb", b"\x80kb"),
        (Format::Vim, b"\0\x80kb", b"\x80kb"),
        (Format::VimEncoding, b"\0utf-8\0\xff", b"\xff"),
    ] {
        let value = decode(wire, format).unwrap();
        assert_eq!(value.text.to_bytes(), body);
        assert_eq!(value.kind, RegisterKind::Charwise);
        assert_eq!(encode(&value, format), wire);
    }
}
