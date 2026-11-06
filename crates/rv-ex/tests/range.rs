use rv_ex::{parse_next, resolve_range};
fn resolve(input: &str) -> Result<rv_ex::ResolvedRange, String> {
    let (command, _) = parse_next(input).unwrap().unwrap();
    resolve_range(&command.range, 4, 10, |base, current| match base {
        rv_ex::AddressBase::Mark('a') => Ok(7),
        rv_ex::AddressBase::Search { .. } => Ok(current + 2),
        _ => Err("missing mark".into()),
    })
}
#[test]
fn defaults_whole_and_zero_are_preserved_for_command_specific_validation() {
    assert_eq!(
        (resolve("r f").unwrap().first, resolve("r f").unwrap().last),
        (4, 4)
    );
    assert_eq!(
        (
            resolve("%r f").unwrap().first,
            resolve("%r f").unwrap().last
        ),
        (1, 10)
    );
    assert_eq!(resolve("0r f").unwrap().last, 0);
}
#[test]
fn comma_and_semicolon_have_different_current_line_contexts() {
    assert_eq!(resolve("2,.+1r f").unwrap().last, 5);
    let semicolon = resolve("2;.+1r f").unwrap();
    assert_eq!(
        (semicolon.first, semicolon.last, semicolon.current),
        (2, 3, 2)
    );
    assert_eq!(resolve("2,/x/r f").unwrap().last, 6);
    assert_eq!(resolve("2;/x/r f").unwrap().last, 4);
}
#[test]
fn marks_last_line_offsets_and_multiple_addresses_resolve_in_order() {
    let result = resolve("1,2,'a+1r f").unwrap();
    assert_eq!((result.first, result.last), (2, 8));
    assert_eq!(resolve("$-2r f").unwrap().last, 8);
}
#[test]
fn invalid_offsets_missing_marks_and_reversed_ranges_are_errors() {
    for command in [
        ".-5r f",
        "$+1r f",
        "'br f",
        "8,2r f",
        "18446744073709551615r f",
    ] {
        assert!(resolve(command).is_err(), "{command}");
    }
}
