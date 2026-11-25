//! 実端末のANSI出力を80列のfooterセルとcursorへ投影する比較用driver。
use std::io::Read;
fn main() {
    let mut bytes = Vec::new();
    std::io::stdin().read_to_end(&mut bytes).unwrap();
    let mut parser = vt100::Parser::new(24, 80, 0);
    parser.process(&bytes);
    let screen = parser.screen();
    let (row, col) = screen.cursor_position();
    let footer: Vec<_> = (0..80)
        .map(|column| {
            let cell = screen.cell(23, column).unwrap();
            let text = cell.contents();
            if text.is_empty() && !cell.is_wide_continuation() {
                " ".to_owned()
            } else {
                text
            }
        })
        .collect();
    let mut result = serde_json::json!({"footer":footer,"cursor":[col,row]});
    if std::env::args().any(|argument| argument == "--full") {
        let grid: Vec<Vec<String>> = (0..24)
            .map(|row| {
                (0..80)
                    .map(|column| {
                        let cell = screen.cell(row, column).unwrap();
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
        result["grid"] = serde_json::json!(grid);
    }
    if std::env::args().any(|argument| argument == "--cursor-visibility") {
        result["cursor_visible"] = serde_json::json!(!screen.hide_cursor());
    }
    let include_underline = std::env::args().any(|arg| arg == "--underline");
    let mut cells = Vec::new();
    for argument in
        std::env::args().filter_map(|arg| arg.strip_prefix("--cell=").map(str::to_owned))
    {
        let (row, col) = argument.split_once(',').expect("row,col");
        let cell = screen
            .cell(row.parse().unwrap(), col.parse().unwrap())
            .expect("valid cell");
        let mut attributes = serde_json::json!({
            "text":if cell.contents().is_empty() { " ".to_owned() } else { cell.contents() },
            "fg":format!("{:?}",cell.fgcolor()),
            "bg":format!("{:?}",cell.bgcolor()),
            "bold":cell.bold(),
            "reverse":cell.inverse(),
        });
        if include_underline {
            attributes["underline"] = serde_json::json!(cell.underline());
        }
        cells.push(attributes);
    }
    if !cells.is_empty() {
        result["cells"] = serde_json::json!(cells);
    }
    println!("{result}");
}
