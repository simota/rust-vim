use rv_engine::{Editor, ExHandler, Key, MappingMode, MappingScope};
fn run(editor: &mut Editor, text: &str) -> Result<(), String> {
    rv_ex::Executor
        .execute(editor, text)
        .map(|effects| assert!(effects.is_empty()))
}
fn definitions(
    editor: &Editor,
    scope: MappingScope,
    mode: MappingMode,
) -> Vec<(Vec<Key>, Vec<Key>, bool)> {
    editor.mapping_definitions_in_scope(scope, mode)
}
#[test]
fn select_updates_preserve_visual_membership_and_remap_flags() {
    for (scope, prefix) in [
        (MappingScope::Global, ""),
        (MappingScope::Buffer, "<buffer> "),
    ] {
        for (command, remap) in [("smap", true), ("snoremap", false)] {
            let mut editor = Editor::default();
            run(&mut editor, &format!("vmap {prefix}Q l")).unwrap();
            run(&mut editor, &format!("{command} {prefix}Q h")).unwrap();
            assert_eq!(
                definitions(&editor, scope, MappingMode::Select),
                vec![(vec![Key::Char('Q')], vec![Key::Char('h')], remap)]
            );
            assert_eq!(
                definitions(&editor, scope, MappingMode::Visual),
                vec![(vec![Key::Char('Q')], vec![Key::Char('l')], true)]
            );
        }
    }
}
#[test]
fn select_removal_and_clear_keep_visual_and_the_other_scope() {
    for command in ["sunmap <buffer> Q", "smapclear <buffer>"] {
        let mut editor = Editor::default();
        run(&mut editor, "vmap Q l").unwrap();
        run(&mut editor, "vmap <buffer> Q h").unwrap();
        run(&mut editor, command).unwrap();
        assert!(definitions(&editor, MappingScope::Buffer, MappingMode::Select).is_empty());
        assert_eq!(
            definitions(&editor, MappingScope::Buffer, MappingMode::Visual).len(),
            1
        );
        assert_eq!(
            definitions(&editor, MappingScope::Global, MappingMode::Select).len(),
            1
        );
    }
}
#[test]
fn select_unique_and_force_fail_without_overwriting_definitions() {
    let mut editor = Editor::default();
    run(&mut editor, "smap Q l").unwrap();
    assert!(run(&mut editor, "smap <buffer> <unique> Q h").is_err());
    assert!(run(&mut editor, "smap! Q h").is_err());
    assert_eq!(
        definitions(&editor, MappingScope::Global, MappingMode::Select),
        vec![(vec![Key::Char('Q')], vec![Key::Char('l')], true)]
    );
    assert!(definitions(&editor, MappingScope::Buffer, MappingMode::Select).is_empty());
}
