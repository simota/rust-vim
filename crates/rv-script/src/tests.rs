use super::*;

#[test]
fn embedded_lua_runs_a_hook_and_returns_ordered_utf8_edits() {
    let script = Plugin::load(
        "test.lua",
        r#"
        assert(_VERSION == 'Lua 5.4')
        return {
            BufRead = function(ctx)
                assert(ctx.event == 'BufRead')
                return {
                    { start = 0, finish = 0, text = '日' },
                    { start = 3, finish = 3, text = 'Z' },
                }
            end,
        }
    "#,
    )
    .unwrap();
    let edits = script.invoke("BufRead", 12, "normal").unwrap();
    assert_eq!(
        edits,
        [
            ScriptEdit {
                range: 0..0,
                text: "日".into()
            },
            ScriptEdit {
                range: 3..3,
                text: "Z".into()
            },
        ]
    );
    assert!(script.invoke("BufWrite", 15, "normal").unwrap().is_empty());
}

#[test]
fn startup_and_event_loops_are_interrupted_by_the_instruction_hook() {
    let error = Plugin::load("loop.lua", "while true do end").err().unwrap();
    assert!(error.contains("命令数の上限"));
    let script = Plugin::load(
        "loop.lua",
        r#"
        return {
            TextChanged = function() while true do end end,
            BufRead = function() return {{start=0, finish=0, text='ok'}} end,
        }
    "#,
    )
    .unwrap();
    assert!(
        script
            .invoke("TextChanged", 0, "normal")
            .unwrap_err()
            .contains("命令数の上限")
    );
    assert_eq!(script.invoke("BufRead", 0, "normal").unwrap()[0].text, "ok");
}

#[test]
fn unavailable_os_and_file_libraries_cannot_run_in_editor_callbacks() {
    let script = Plugin::load(
        "pure.lua",
        r#"
        assert(os == nil and io == nil and package == nil and debug == nil)
        assert(dofile == nil and loadfile == nil and pcall == nil)
        assert(print == nil and warn == nil)
        return {}
    "#,
    )
    .unwrap();
    assert!(script.invoke("BufRead", 0, "normal").unwrap().is_empty());
}
