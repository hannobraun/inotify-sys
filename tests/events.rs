extern crate inotify_sys;

use inotify_sys::{inotify_event, inotify_event_with_name, IN_CREATE};
use std::mem::{size_of, size_of_val};

fn header(len: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&7i32.to_ne_bytes());
    bytes.extend_from_slice(&IN_CREATE.to_ne_bytes());
    bytes.extend_from_slice(&42u32.to_ne_bytes());
    bytes.extend_from_slice(&len.to_ne_bytes());
    bytes
}

#[test]
fn reads_name_in_place_at_any_byte_offset() {
    let name = b"a\xff\0\0";
    let mut record = header(name.len() as u32);
    record.extend_from_slice(name);
    let mut bytes = vec![0; 4 + record.len()];

    for offset in 0..4 {
        let buffer = &mut bytes[offset..offset + record.len()];
        buffer.copy_from_slice(&record);
        let event = inotify_event_with_name::from_buffer(buffer).unwrap();

        assert_eq!(event.header().wd, 7);
        assert_eq!(event.header().mask, IN_CREATE);
        assert_eq!(event.header().cookie, 42);
        assert_eq!(event.header().len, 4);
        assert_eq!(&event.name, name);
        let start = size_of::<inotify_event>();
        assert_eq!(event.name.as_ptr(), buffer[start..].as_ptr());
        assert_eq!(size_of_val(event), size_of::<inotify_event>() + name.len());
    }
}

#[test]
fn empty_name_does_not_include_the_next_event() {
    let mut bytes = header(0);
    bytes.extend_from_slice(&header(4));
    bytes.extend_from_slice(b"abc\0");

    let first = inotify_event_with_name::from_buffer(&bytes).unwrap();
    assert!(first.name.is_empty());
    assert_eq!(size_of_val(first), size_of::<inotify_event>());

    let second = inotify_event_with_name::from_buffer(&bytes[size_of_val(first)..]).unwrap();
    assert_eq!(&second.name, b"abc\0");
}

#[test]
fn rejects_incomplete_headers_and_names() {
    let mut bytes = header(4);
    bytes.extend_from_slice(b"abc\0");
    for end in 0..bytes.len() {
        assert!(inotify_event_with_name::from_buffer(&bytes[..end]).is_none());
    }
    assert!(inotify_event_with_name::from_buffer(&header(u32::MAX)).is_none());
}
