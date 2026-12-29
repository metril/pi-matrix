//! Watches one file in a directory with inotify; the directory need not exist yet.

use std::ffi::CString;
use std::future::Future;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::io::unix::AsyncFd;

/// On the directory itself: the file arriving, being finished, leaving or changing access.
const FILE: u32 = libc::IN_MOVED_TO
    | libc::IN_CLOSE_WRITE
    | libc::IN_DELETE
    | libc::IN_MOVED_FROM
    | libc::IN_ATTRIB
    | libc::IN_DELETE_SELF
    | libc::IN_MOVE_SELF;
/// On an ancestor: something appears, or becomes readable.
const PARENT: u32 = libc::IN_CREATE
    | libc::IN_MOVED_TO
    | libc::IN_ATTRIB
    | libc::IN_DELETE_SELF
    | libc::IN_MOVE_SELF;

struct Inotify(AsyncFd<OwnedFd>);

impl Inotify {
    fn new() -> io::Result<Self> {
        // SAFETY: inotify_init1 returns a new descriptor that nothing else owns.
        let fd = unsafe { libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC) };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: `fd` is valid and owned from here on.
        let fd = unsafe { OwnedFd::from_raw_fd(fd) };
        // SAFETY: the `AsyncFd` owns the descriptor, so it stays open while registered.
        Ok(Self(
            unsafe { AsyncFd::register(fd) }.map_err(io::Error::from)?,
        ))
    }

    fn add(&self, path: &Path, mask: u32) -> io::Result<i32> {
        let c = CString::new(path.as_os_str().as_bytes())?;
        // SAFETY: `c` is NUL-terminated and outlives the call.
        let wd = unsafe {
            libc::inotify_add_watch(self.0.as_raw_fd(), c.as_ptr(), mask | libc::IN_ONLYDIR)
        };
        if wd < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(wd)
        }
    }

    /// The (mask, name) of the queued events, waiting for at least one.
    async fn read(&self) -> io::Result<Vec<(u32, Vec<u8>)>> {
        const HEAD: usize = std::mem::size_of::<libc::inotify_event>();
        let mut buf = [0u8; 4096];
        loop {
            let mut ready = self.0.readable().await?;
            let n = ready.try_io(|fd| {
                // SAFETY: the kernel writes at most `buf.len()` bytes into `buf`.
                let n = unsafe { libc::read(fd.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len()) };
                usize::try_from(n).map_err(|_| io::Error::last_os_error())
            });
            let Ok(n) = n else { continue };
            let n = n?;
            let mut out = Vec::new();
            let mut at = 0;
            while at + HEAD <= n {
                // SAFETY: a whole header lies inside `buf`; it may be unaligned.
                let e: libc::inotify_event =
                    unsafe { std::ptr::read_unaligned(buf.as_ptr().add(at).cast()) };
                let end = (at + HEAD + e.len as usize).min(n);
                let name = buf[at + HEAD..end]
                    .split(|&b| b == 0)
                    .next()
                    .unwrap_or_default();
                out.push((e.mask, name.to_vec()));
                at = end;
            }
            return Ok(out);
        }
    }
}

/// Calls `changed` whenever `dir/name` may have changed, and once each time the watch is
/// (re)established, so nothing is missed. Never returns unless inotify itself fails.
pub async fn watch<F, Fut>(dir: PathBuf, name: &str, mut changed: F) -> io::Result<()>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = ()>,
{
    loop {
        let ino = Inotify::new()?;
        // The directory, else the nearest ancestor that can be watched.
        let mut target = None;
        for p in dir.ancestors().filter(|p| !p.as_os_str().is_empty()) {
            let mask = if p == dir { FILE } else { PARENT };
            if ino.add(p, mask).is_ok() {
                target = Some(p.to_path_buf());
                break;
            }
        }
        let Some(target) = target else {
            return Err(io::Error::other(format!("cannot watch {}", dir.display())));
        };
        if target != dir {
            changed().await;
            // It may have appeared between the failed watch and this one.
            let next = dir.ancestors().take_while(|p| *p != target).last();
            let mask = if next == Some(dir.as_path()) {
                FILE
            } else {
                PARENT
            };
            if next.is_some_and(|p| ino.add(p, mask).is_ok()) {
                continue;
            }
            ino.read().await?;
            continue;
        }
        changed().await;
        loop {
            let events = ino.read().await?;
            let gone = libc::IN_IGNORED | libc::IN_DELETE_SELF | libc::IN_MOVE_SELF;
            if events.iter().any(|(m, _)| m & gone != 0) {
                break;
            }
            if events
                .iter()
                .any(|(m, n)| m & libc::IN_Q_OVERFLOW != 0 || n == name.as_bytes())
            {
                changed().await;
            }
        }
        // A short pause, once, so a directory being swapped cannot spin this loop.
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;
    use tokio::sync::mpsc;

    /// Waits until the content seen by a callback is `want`.
    async fn sees(rx: &mut mpsc::UnboundedReceiver<Option<String>>, want: Option<&str>) {
        let end = Instant::now() + Duration::from_secs(5);
        while Instant::now() < end {
            let got = tokio::time::timeout(Duration::from_secs(5), rx.recv()).await;
            if got.ok().flatten().is_some_and(|g| g.as_deref() == want) {
                return;
            }
        }
        panic!("never saw {want:?}");
    }

    #[tokio::test]
    async fn follows_a_file_through_missing_and_deleted_directories() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("a/b");
        let file = dir.join("f");
        let (tx, mut rx) = mpsc::unbounded_channel();
        let (d, f) = (dir.clone(), file.clone());
        let task = tokio::spawn(async move {
            watch(d, "f", move || {
                let _ = tx.send(std::fs::read_to_string(&f).ok());
                std::future::ready(())
            })
            .await
        });
        sees(&mut rx, None).await;
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&file, "one").unwrap();
        sees(&mut rx, Some("one")).await;
        std::fs::write(dir.join("t"), "two").unwrap();
        std::fs::rename(dir.join("t"), &file).unwrap();
        sees(&mut rx, Some("two")).await;
        std::fs::remove_file(&file).unwrap();
        sees(&mut rx, None).await;
        std::fs::remove_dir_all(tmp.path().join("a")).unwrap();
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&file, "three").unwrap();
        sees(&mut rx, Some("three")).await;
        task.abort();
    }
}
