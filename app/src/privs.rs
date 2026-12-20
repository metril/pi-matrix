//! Dropping root after the hardware is initialised, and sharing a socket with that user.

use std::ffi::CString;

/// Switch to `user` (all its groups) for good. A no-op when not root.
/// hzeller's own drop only knows the user "daemon" (no flag for another), and it runs before
/// the LED strip is initialised, so the app drops once all hardware is open.
pub fn drop_to(user: &str) -> Result<(), String> {
    // SAFETY: plain libc calls; the passwd entry is read before any other libc user call.
    unsafe {
        if libc::geteuid() != 0 {
            return Ok(());
        }
        let name = CString::new(user).map_err(|e| e.to_string())?;
        let pw = libc::getpwnam(name.as_ptr());
        if pw.is_null() {
            return Err(format!("no user {user}"));
        }
        let (uid, gid) = ((*pw).pw_uid, (*pw).pw_gid);
        if uid == 0 {
            return Err(format!("user {user} is root"));
        }
        if libc::initgroups(name.as_ptr(), gid) != 0
            || libc::setgid(gid) != 0
            || libc::setuid(uid) != 0
        {
            return Err(format!(
                "cannot become {user}: {}",
                std::io::Error::last_os_error()
            ));
        }
        if libc::setuid(0) == 0 {
            return Err("privileges can be regained".into());
        }
    }
    Ok(())
}

/// Gid of `group`, if it exists.
pub fn group_gid(group: &str) -> Option<u32> {
    let name = CString::new(group).ok()?;
    // SAFETY: getgrnam returns null or a valid static entry.
    let g = unsafe { libc::getgrnam(name.as_ptr()) };
    (!g.is_null()).then(|| unsafe { (*g).gr_gid })
}

/// Make a socket usable by members of `group` only (mode 0660, group `group`).
pub fn share_socket(path: &std::path::Path, group: &str) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let gid = group_gid(group).ok_or_else(|| format!("no group {group}"))?;
    std::os::unix::fs::chown(path, None, Some(gid)).map_err(|e| e.to_string())?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o660))
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn drop_is_noop_when_not_root() {
        // SAFETY: geteuid has no preconditions.
        if unsafe { libc::geteuid() } != 0 {
            assert!(super::drop_to("nobody").is_ok());
        }
    }

    #[test]
    fn unknown_group_is_none() {
        assert!(super::group_gid("no-such-group-xyz").is_none());
        assert!(super::group_gid("root").is_some());
    }
}
