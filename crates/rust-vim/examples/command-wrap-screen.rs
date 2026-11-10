//! サイズ変更を含むPTYログを、各ioctl時点の寸法で再生する。
use std::io::Read;
fn main() {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    let (bytes, changes): (Vec<u8>, Vec<(usize, u16, u16)>) = serde_json::from_str(&input).unwrap();
    let mut parser = vt100::Parser::new(24, 80, 0);
    let mut offset = 0;
    for (end, rows, cols) in changes {
        assert!(end >= offset && end <= bytes.len());
        parser.process(&bytes[offset..end]);
        parser.set_size(rows, cols);
        offset = end;
    }
    parser.process(&bytes[offset..]);
    let screen = parser.screen();
    let (rows, cols) = screen.size();
    let (row, col) = screen.cursor_position();
    let grid: Vec<Vec<String>> = (0..rows)
        .map(|row| {
            (0..cols)
                .map(|col| {
                    let cell = screen.cell(row, col).unwrap();
                    let text = cell.contents();
                    if text.is_empty() && !cell.is_wide_continuation() {
                        " ".into()
                    } else {
                        text
                    }
                })
                .collect()
        })
        .collect();
    println!("{}", serde_json::json!({"grid":grid,"cursor":[col,row]}));
}
