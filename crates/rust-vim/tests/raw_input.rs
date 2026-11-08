use rust_vim::input::{RawInput, RawRead};
use std::{
    io::{Read, Write},
    os::fd::{AsFd, AsRawFd},
    os::unix::net::UnixStream,
    time::Duration,
};
#[test]
fn bounded_read_leaves_the_unread_tail_in_the_os_queue() {
    let (mut source, mut peer) = UnixStream::pair().unwrap();
    let mut input = RawInput::from_fd(&source).unwrap();
    let bytes = b"\x1b\0\xff\xe6\x97\xa5tail";
    peer.write_all(bytes).unwrap();
    assert_eq!(
        input.read_packet(Some(Duration::ZERO), 3).unwrap(),
        RawRead::Bytes(bytes[..3].to_vec())
    );
    let mut tail = vec![0; bytes.len() - 3];
    source.read_exact(&mut tail).unwrap();
    assert_eq!(tail, bytes[3..]);
}
#[test]
fn timeout_is_distinct_from_eof_and_readable_data_is_drained_before_eof() {
    let (source, mut peer) = UnixStream::pair().unwrap();
    let mut input = RawInput::from_fd(&source).unwrap();
    assert_eq!(
        input.read_packet(Some(Duration::ZERO), 8).unwrap(),
        RawRead::Timeout
    );
    peer.write_all(b"AB").unwrap();
    drop(peer);
    assert_eq!(
        input.read_packet(Some(Duration::ZERO), 1).unwrap(),
        RawRead::Bytes(vec![b'A'])
    );
    assert_eq!(
        input.read_packet(None, 8).unwrap(),
        RawRead::Bytes(vec![b'B'])
    );
    assert_eq!(input.read_packet(None, 8).unwrap(), RawRead::Eof);
}
#[test]
fn zero_limit_is_an_error_and_does_not_consume_input() {
    let (source, mut peer) = UnixStream::pair().unwrap();
    let mut input = RawInput::from_fd(&source).unwrap();
    peer.write_all(b"X").unwrap();
    assert_eq!(
        input
            .read_packet(Some(Duration::ZERO), 0)
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::InvalidInput
    );
    assert_eq!(
        input.read_packet(None, 1).unwrap(),
        RawRead::Bytes(vec![b'X'])
    );
}
#[test]
fn the_private_descriptor_is_owned_and_closed_on_exec() {
    let (source, mut peer) = UnixStream::pair().unwrap();
    let mut input = RawInput::from_fd(&source).unwrap();
    assert_ne!(input.as_fd().as_raw_fd(), source.as_raw_fd());
    assert!(
        rustix::io::fcntl_getfd(input.as_fd())
            .unwrap()
            .contains(rustix::io::FdFlags::CLOEXEC)
    );
    drop(source);
    peer.write_all(b"owned").unwrap();
    assert_eq!(
        input.read_packet(None, 8).unwrap(),
        RawRead::Bytes(b"owned".to_vec())
    );
}
