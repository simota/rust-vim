use rv_engine::{ByteText, CommandLineEcho, format_native_message};
use serde_json::Value;

#[test]
fn native_replacement_question_preserves_background_cells_and_physical_cursor() {
    let fixture: Value =
        serde_json::from_str(include_str!("fixtures/native_replacement_messages.json")).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 8);
    for case in cases {
        let mut bytes = b"replace with ".to_vec();
        bytes.extend(serde_json::from_value::<Vec<u8>>(case["replacement"].clone()).unwrap());
        bytes.extend_from_slice(b" (y/n/a/q/l/^E/^Y)?");
        let formatted = format_native_message(&bytes, false);
        let echo = CommandLineEcho::message_echo(
            &ByteText::from_bytes(formatted.bytes()),
            case["background"].as_str().unwrap(),
            80,
            Default::default(),
        );
        let mut display = String::new();
        let mut column = 0;
        for cell in echo.cells {
            if cell.width == 0 {
                continue;
            }
            display.extend(std::iter::repeat_n(' ', cell.column.saturating_sub(column)));
            display.push_str(&cell.text);
            column = cell.column + cell.width;
        }
        assert_eq!(
            display.trim_end(),
            case["display"].as_str().unwrap(),
            "{} display",
            case["name"]
        );
        assert_eq!(
            echo.cursor,
            Some(case["cursor"].as_u64().unwrap() as usize),
            "{} cursor",
            case["name"]
        );
    }
}
