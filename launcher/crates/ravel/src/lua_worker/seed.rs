//! Ravel's own `getrandom` for the GNU/Linux targets
//! (`docs/specs/lua-configuration.md`, *Runtime and bindings*).
//!
//! `mlua-sys` 0.14.0 seeds each Lua 5.5 state with `libc::getrandom`
//! (`src/lua55/lauxlib.rs`, `luaL_makeseed`). glibc added that function in
//! 2.25, so a link against Ravel's glibc 2.17 floor fails with
//! `undefined symbol: getrandom`. This definition satisfies the link. It makes
//! the `getrandom` system call directly, which Linux has had since 3.17.
//!
//! A definition in the executable comes before the one in `libc.so`, so on a
//! newer glibc every caller in the process reaches this function too. It
//! returns what glibc's wrapper returns: the byte count, or -1 with `errno`
//! set.
//! https://man7.org/linux/man-pages/man2/getrandom.2.html

/// Fill `buflen` bytes at `buf` from the kernel's random source, as glibc's
/// `getrandom` does.
///
/// # Safety
///
/// `buf` must be valid for writes of `buflen` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn getrandom(
    buf: *mut libc::c_void,
    buflen: libc::size_t,
    flags: libc::c_uint,
) -> libc::ssize_t {
    // SAFETY: the caller guarantees that `buf` is writable for `buflen` bytes.
    // The kernel checks `flags` and reports an invalid value through `errno`.
    unsafe { libc::syscall(libc::SYS_getrandom, buf, buflen, flags) as libc::ssize_t }
}

#[cfg(test)]
mod tests {
    /// The seed call of `mlua-sys` gets its four bytes.
    #[test]
    fn the_seed_call_gets_four_bytes() {
        let mut seed = 0u32;
        // SAFETY: `seed` is four writable bytes.
        let filled = unsafe {
            super::getrandom(
                (&raw mut seed).cast(),
                size_of::<u32>(),
                libc::GRND_NONBLOCK,
            )
        };
        assert_eq!(filled, 4);
    }
}
