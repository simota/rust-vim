use rv_engine::{
    Editor, Event, InputBufferEvent, Key, KeySource, MappingMode, Register, RegisterKind,
    RegisterName,
};
#[test]
fn an_opted_in_observer_receives_mapping_rewrites_before_generated_consumption() {
    let mut editor = Editor::with_text("abc".into());
    editor
        .set_mapping(
            &[MappingMode::Normal],
            vec![Key::Char('l'), Key::Char('q')],
            vec![Key::Char('x')],
            true,
        )
        .unwrap();
    assert!(editor.take_input_buffer_events().is_none());
    editor.observe_input_buffer();
    editor.handle(Event::Key(Key::Char('l')));
    assert!(editor.take_input_buffer_events().unwrap().is_empty());
    editor.handle(Event::Key(Key::Char('q')));
    let events = editor.take_input_buffer_events().unwrap();
    assert!(
        matches!(&events[0],InputBufferEvent::Mapping {prefix,replacement} if prefix.len()==2 && prefix.iter().all(|key|key.source==KeySource::Typed) && replacement==&[Key::Char('x')])
    );
    assert!(matches!(&events[1],InputBufferEvent::Consume(key) if key.source==KeySource::Mapped));
    assert_eq!(events.len(), 2);
    assert_eq!(editor.buffer().text(), "bc");
}
#[test]
fn macro_insertion_is_observed_after_the_register_key_and_before_replay() {
    let mut editor = Editor::with_text("abc".into());
    editor.set_register(
        RegisterName::new('a').unwrap(),
        Register {
            text: "l".into(),
            kind: RegisterKind::Charwise,
        },
    );
    editor.observe_input_buffer();
    editor.handle(Event::Key(Key::Char('@')));
    editor.handle(Event::Key(Key::Char('a')));
    let events = editor.take_input_buffer_events().unwrap();
    assert!(matches!(&events[0],InputBufferEvent::Consume(key) if key.key==Key::Char('@')));
    assert!(matches!(&events[1],InputBufferEvent::Consume(key) if key.key==Key::Char('a')));
    assert!(
        matches!(&events[2],InputBufferEvent::Macro {keys,count} if keys==&[Key::Char('l')] && *count==1)
    );
    assert!(matches!(&events[3],InputBufferEvent::Consume(key) if key.source==KeySource::Macro));
    assert_eq!(editor.cursor(), (0, 1));
}
