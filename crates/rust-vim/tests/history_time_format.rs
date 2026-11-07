use rust_vim::format_history_times;

#[test]
fn relative_history_times_use_native_singular_and_plural_at_the_boundary() {
    assert_eq!(
        format_history_times(1000, &[1000, 999, 901]).unwrap(),
        vec!["0 seconds ago", "1 second ago", "99 seconds ago"]
    );
}

#[test]
fn future_headers_keep_a_signed_relative_age() {
    assert_eq!(
        format_history_times(1000, &[1001, 1200]).unwrap(),
        vec!["-1 seconds ago", "-200 seconds ago"]
    );
}

#[test]
fn relative_history_ages_use_native_long_wrap() {
    assert_eq!(
        format_history_times(isize::MIN, &[isize::MAX]).unwrap(),
        vec!["1 second ago"]
    );
    assert_eq!(
        format_history_times(isize::MAX, &[isize::MIN]).unwrap(),
        vec!["-1 seconds ago"]
    );
}
