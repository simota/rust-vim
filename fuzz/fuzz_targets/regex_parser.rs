#![no_main]
use libfuzzer_sys::fuzz_target;
use rv_regex::Expr;
fn depth(expr: &Expr) -> usize {
    1 + match expr {
        Expr::Sequence(nodes) | Expr::Alternative(nodes) => {
            nodes.iter().map(depth).max().unwrap_or(0)
        }
        Expr::Group { expr, .. } | Expr::Repeat { expr, .. } | Expr::Look { expr, .. } => {
            depth(expr)
        }
        _ => 0,
    }
}
fuzz_target!(|data: &[u8]| {
    let text = rv_regex::ByteText::from_bytes(data);
    for result in [
        rv_regex::parse_text(&text),
        rv_regex::parse_string_text(&text),
    ] {
        if let Ok(ast) = result {
            assert!(ast.groups <= 9, "Vimのcapture上限");
            assert!(depth(&ast.expr) <= 128, "ASTの深さ上限");
        }
    }
    if let Ok(text) = std::str::from_utf8(data) {
        for result in [rv_regex::parse(text), rv_regex::parse_string(text)] {
            if let Ok(ast) = result {
                assert!(ast.groups <= 9, "Vimのcapture上限");
                assert!(depth(&ast.expr) <= 128, "ASTの深さ上限");
            }
        }
    }
});
