//! Luau sandbox spike: sandboxed VM with an instruction budget.
use mlua::{Lua, Result, VmState};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

/// Create a sandboxed Luau VM that aborts a running script after `budget` interrupt callbacks.
pub fn sandboxed_vm(budget: u64) -> Result<Lua> {
    let lua = Lua::new();
    lua.sandbox(true)?;
    let calls = Arc::new(AtomicU64::new(0));
    lua.set_interrupt(move |_| {
        if calls.fetch_add(1, Ordering::Relaxed) >= budget {
            Err(mlua::Error::runtime("script budget exceeded"))
        } else {
            Ok(VmState::Continue)
        }
    });
    Ok(lua)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_simple_script() {
        let lua = sandboxed_vm(1_000_000).unwrap();
        let v: i64 = lua.load("return 1 + 2").eval().unwrap();
        assert_eq!(v, 3);
    }

    #[test]
    fn os_and_io_are_unavailable() {
        let lua = sandboxed_vm(1_000_000).unwrap();
        let v: bool = lua
            .load("return os == nil or os.execute == nil")
            .eval()
            .unwrap();
        assert!(v);
        let v: bool = lua.load("return io == nil").eval().unwrap();
        assert!(v);
    }

    #[test]
    fn infinite_loop_is_killed() {
        let lua = sandboxed_vm(1_000).unwrap();
        let err = lua.load("while true do end").exec().unwrap_err();
        assert!(err.to_string().contains("budget exceeded"), "{err}");
    }
}
