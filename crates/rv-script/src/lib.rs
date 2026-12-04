//! Run Lua plugin callbacks synchronously with a bounded interpreter.

use mlua::{Function, HookTriggers, Lua, LuaOptions, StdLib, Table, Value, chunk::ChunkMode};
pub use rv_engine::ScriptEdit;
use rv_engine::{ScriptContext, ScriptHook};

const INSTRUCTION_LIMIT: u32 = 100_000;
const MEMORY_LIMIT: usize = 8 * 1024 * 1024;
const EDIT_LIMIT: usize = 1024;

pub struct Plugin {
    lua: Lua,
    hooks: Table,
}

impl Plugin {
    pub fn load(name: &str, source: &str) -> Result<Self, String> {
        Self::load_lua(name, source).map_err(|error| error.to_string())
    }

    fn load_lua(name: &str, source: &str) -> mlua::Result<Self> {
        let lua = Lua::new_with(
            StdLib::STRING | StdLib::TABLE | StdLib::MATH | StdLib::UTF8,
            LuaOptions::default(),
        )?;
        lua.set_memory_limit(MEMORY_LIMIT)?;
        for name in [
            "dofile",
            "loadfile",
            "load",
            "require",
            "print",
            "warn",
            "setmetatable",
            "getmetatable",
            "pcall",
            "xpcall",
        ] {
            // File I/O and finalizers may run outside a callback; protected
            // calls could catch an instruction-budget error and continue.
            lua.globals().raw_set(name, Value::Nil)?;
        }
        let initializer = lua
            .load(source)
            .set_name(name)
            .set_mode(ChunkMode::Text)
            .into_function()?;
        let hooks = match limited(&lua, initializer, ())? {
            Value::Table(hooks) => hooks,
            Value::Nil => lua.create_table()?,
            _ => {
                return Err(mlua::Error::RuntimeError(
                    "Luaの戻り値にはフックの表が必要です".into(),
                ));
            }
        };
        Ok(Self { lua, hooks })
    }

    /// Run the `event` hook with only `event`, `bytes` and `mode` in its context.
    /// The editor calls hooks through [`ScriptHook::run`], which also passes the
    /// cursor, the path and `read`.
    pub fn invoke(&self, event: &str, bytes: usize, mode: &str) -> Result<Vec<ScriptEdit>, String> {
        self.invoke_lua(event, bytes, mode, |_| Ok(()))
            .map_err(|error| error.to_string())
    }

    fn invoke_lua(
        &self,
        event: &str,
        bytes: usize,
        mode: &str,
        augment_context: impl FnOnce(&Table) -> mlua::Result<()>,
    ) -> mlua::Result<Vec<ScriptEdit>> {
        let Some(callback) = self.hooks.raw_get::<Option<Function>>(event)? else {
            return Ok(Vec::new());
        };
        let context = self.lua.create_table()?;
        context.raw_set("event", event)?;
        context.raw_set("bytes", bytes)?;
        context.raw_set("mode", mode)?;
        augment_context(&context)?;
        match limited(&self.lua, callback, context)? {
            Value::Nil => Ok(Vec::new()),
            Value::Table(result) if result.raw_len() <= EDIT_LIMIT => result
                .sequence_values::<Table>()
                .map(|entry| {
                    let entry = entry?;
                    Ok(ScriptEdit {
                        range: entry.raw_get::<usize>("start")?
                            ..entry.raw_get::<usize>("finish")?,
                        text: entry.raw_get::<String>("text")?,
                    })
                })
                .collect(),
            _ => Err(mlua::Error::RuntimeError(
                "Luaのフックは編集の配列を返してください".into(),
            )),
        }
    }
}

impl ScriptHook for Plugin {
    fn run(&self, context: ScriptContext<'_>) -> Result<Vec<ScriptEdit>, String> {
        self.lua
            .scope(|scope| {
                self.invoke_lua(
                    context.event.name(),
                    context.snapshot.len_bytes(),
                    context.mode,
                    |table| {
                        table.raw_set("cursor_line", context.cursor.line)?;
                        table.raw_set("cursor_byte", context.cursor.byte)?;
                        if let Some(path) = context.path {
                            table.raw_set(
                                "path",
                                self.lua
                                    .create_string(path.as_os_str().as_encoded_bytes())?,
                            )?;
                        }
                        table.raw_set(
                            "read",
                            scope.create_function(|lua, (start, finish): (usize, usize)| {
                                if finish < start || finish - start > 1024 * 1024 {
                                    return Err(mlua::Error::RuntimeError(
                                        "Luaの読込範囲が長すぎます".into(),
                                    ));
                                }
                                let text = context.snapshot.text_range(start..finish).ok_or_else(
                                    || mlua::Error::RuntimeError("無効なLuaの読込範囲です".into()),
                                )?;
                                lua.create_string(text.as_str())
                            })?,
                        )?;
                        Ok(())
                    },
                )
            })
            .map_err(|error| error.to_string())
    }
}

fn limited(lua: &Lua, function: Function, args: impl mlua::IntoLuaMulti) -> mlua::Result<Value> {
    let thread = lua.create_thread(function)?;
    thread.set_hook(
        HookTriggers::new().every_nth_instruction(INSTRUCTION_LIMIT),
        |_, _| {
            Err(mlua::Error::RuntimeError(
                "Luaの命令数の上限に達しました".into(),
            ))
        },
    )?;
    let result = thread.resume(args);
    thread.remove_hook();
    result
}

#[cfg(test)]
mod tests;
