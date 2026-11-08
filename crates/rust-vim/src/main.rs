fn main() -> std::io::Result<()> {
    rust_vim::app::run(std::env::args_os().skip(1), rv_engine::Editor::default())
}
