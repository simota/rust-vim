//! 固定Nativeとの比較用に、全Unicode scalarのPOSIX所属を観測する。
use rv_core::Buffer;
use rv_regex::{CompileOptions, Regex};
use serde_json::json;

fn main() {
    let patterns = ["[[:lower:]]", "[[:upper:]]", "[[:print:]]"];
    let regexes =
        patterns.map(|pattern| Regex::compile(pattern, CompileOptions::default()).unwrap());
    let mut lower = Vec::new();
    let mut upper = Vec::new();
    let mut nonprint = Vec::new();
    let mut scalars = 0;
    for code in 0..=0x10ffff {
        let Some(character) = char::from_u32(code) else {
            continue;
        };
        let text = character.to_string();
        let snapshot = Buffer::new(text.clone()).snapshot();
        let mut belongs = [false; 3];
        for (index, regex) in regexes.iter().enumerate() {
            if let Some(found) = regex.find(&snapshot, 0, None).unwrap() {
                assert_eq!(
                    found.range,
                    0..text.len(),
                    "{} U+{code:04X}",
                    patterns[index]
                );
                assert_eq!(found.groups[0], Some(0..text.len()));
                belongs[index] = true;
            }
        }
        if let Ok(ast) = rv_regex::parse(&text) {
            assert_eq!(ast.has_uppercase, belongs[1], "smartcase U+{code:04X}");
        } else {
            assert!(!belongs[1], "uppercase scalar must parse U+{code:04X}");
        }
        if belongs[0] {
            lower.push(code);
        }
        if belongs[1] {
            upper.push(code);
        }
        if !belongs[2] {
            nonprint.push(code);
        }
        scalars += 1;
        if code % 65536 == 0 {
            eprintln!("POSIX Rust scalar U+{code:04X}");
        }
    }
    println!(
        "{}",
        json!({"scalars":scalars,"lower":lower,"upper":upper,"nonprint":nonprint})
    );
}
