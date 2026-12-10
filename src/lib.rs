// greeting: a native module for neoc, written the way every module repository writes one
// (https://github.com/flying-dice/neoc-module-template).
//
// #[mlua_ir::module("greeting")] declares the API (the luau-lsp declarations can be generated from it);
// neoc_module::module!(greeting, api) makes the luaopen_greeting entry that require("greeting") calls and the
// neoc_module_abi that tells neoc which neoc, Luau and mlua the library was built for. The name in both IS the module
// name: it must match the [lib] name in Cargo.toml.
//
// FFI rules: mlua turns a Rust panic into a Lua error, but don't lean on it. No unwrap or expect in a function Lua
// calls: return mlua::Result and let the error raise in Lua, never unwind across the FFI line.
use neoc_module::{mlua, mlua_ir};

/// greeting, a native module for neoc.
#[mlua_ir::module("greeting")]
mod api {
    use super::mlua;

    /// The library's version. Prove the load from Lua: `print(require("greeting").version)`.
    #[allow(non_upper_case_globals)]
    pub const version: &str = env!("CARGO_PKG_VERSION");

    /// A greeting for `who`. Returning Err raises a Lua error the caller can pcall.
    ///
    /// ```luau
    /// assert(greeting.greet("world") == "hello, world")
    /// assert(not pcall(greeting.greet, ""))
    /// ```
    pub fn greet(who: String) -> mlua::Result<String> {
        if who.is_empty() {
            return Err(mlua::Error::runtime("greet: name must not be empty"));
        }
        Ok(format!("hello, {who}"))
    }
}

neoc_module::module!(greeting, api);
