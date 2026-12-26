use std::{
    io::{ErrorKind, Read, Write},
    path::PathBuf,
    sync::{Arc, atomic::Ordering, mpsc},
    thread,
    time::Duration,
};

use portable_pty::{CommandBuilder, PtySize, native_pty_system};

use super::{GridSize, TerminalEvents};

impl From<GridSize> for PtySize {
    fn from(size: GridSize) -> Self {
        Self {
            rows: size.rows,
            cols: size.cols,
            pixel_width: size.cols.saturating_mul(size.cell_width),
            pixel_height: size.rows.saturating_mul(size.cell_height),
        }
    }
}

pub(super) struct ShellSession {
    resize: mpsc::Sender<PtySize>,
    #[cfg(unix)]
    master: Arc<std::sync::Mutex<Box<dyn portable_pty::MasterPty + Send>>>,
    #[cfg(unix)]
    pid: Option<u32>,
}

impl ShellSession {
    pub(super) fn start(
        output: async_channel::Sender<Vec<u8>>,
        events: Arc<TerminalEvents>,
        input: mpsc::Receiver<Vec<u8>>,
        cwd: PathBuf,
        size: GridSize,
    ) -> anyhow::Result<Self> {
        Self::start_with_profile(output, events, input, cwd, size, false)
    }
    pub(super) fn start_with_profile(
        output: async_channel::Sender<Vec<u8>>,
        events: Arc<TerminalEvents>,
        input: mpsc::Receiver<Vec<u8>>,
        cwd: PathBuf,
        size: GridSize,
        clean: bool,
    ) -> anyhow::Result<Self> {
        #[cfg(windows)]
        let mut command = powershell(clean);
        #[cfg(unix)]
        let mut command = if clean {
            CommandBuilder::new("/bin/sh")
        } else {
            CommandBuilder::new_default_prog()
        };
        if let Some(dir) = cwd
            .is_dir()
            .then_some(cwd)
            .or_else(|| std::env::home_dir().filter(|home| home.is_dir()))
        {
            command.cwd(dir);
        }
        command.env("TERM", "xterm-256color");
        command.env("COLORTERM", "truecolor");

        let pair = native_pty_system().openpty(size.into())?;
        let mut reader = pair.master.try_clone_reader()?;
        let mut writer = pair.master.take_writer()?;

        // Keep both directions live during startup. ConPTY can request a cursor
        // report before PowerShell starts, and a large paste can block writes.
        let writer_events = events.clone();
        thread::Builder::new()
            .name("pty-input".into())
            .spawn(move || {
                while let Ok(bytes) = input.recv() {
                    if writer_events.exited.load(Ordering::Acquire)
                        || writer.write_all(&bytes).is_err()
                    {
                        break;
                    }
                }
            })?;
        thread::Builder::new()
            .name("pty-output".into())
            .spawn(move || {
                let mut buffer = [0; 16 * 1024];
                loop {
                    match reader.read(&mut buffer) {
                        Ok(0) => break,
                        Ok(n) => {
                            if output.send_blocking(buffer[..n].to_vec()).is_err() {
                                break;
                            }
                        }
                        Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                        Err(_) => break,
                    }
                }
                events.exited.store(true, Ordering::Release);
                // Wake a writer waiting for input even if the closed pane stays open.
                let _ = events.input.send(Vec::new());
            })?;

        let mut child = pair.slave.spawn_command(command)?;
        drop(pair.slave);
        let (resize, requests) = mpsc::channel();
        let master = Arc::new(std::sync::Mutex::new(pair.master));
        let session = Self {
            resize,
            #[cfg(unix)]
            master: master.clone(),
            #[cfg(unix)]
            pid: child.process_id(),
        };
        // Closing a ConPTY can block while it drains output. Keep that work,
        // resizing, and reaping the child off the UI thread. Dropping the
        // session disconnects requests and terminates only a still-live shell.
        thread::spawn(move || {
            while let Ok(None) = child.try_wait() {
                match requests.recv_timeout(Duration::from_millis(200)) {
                    Ok(size) => {
                        let _ = master.lock().unwrap().resize(size);
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => continue,
                    Err(mpsc::RecvTimeoutError::Disconnected) => {
                        let _ = child.kill();
                        let _ = child.wait();
                        break;
                    }
                }
            }
        });
        Ok(session)
    }

    pub(super) fn resize(&self, size: GridSize) {
        let _ = self.resize.send(size.into());
    }

    #[cfg(unix)]
    pub(super) fn cwd(&self) -> Option<PathBuf> {
        self.master
            .lock()
            .unwrap()
            .process_group_leader()
            .and_then(|pid| process_cwd(pid as u32))
            .or_else(|| self.pid.and_then(process_cwd))
    }
}

#[cfg(windows)]
fn powershell(clean: bool) -> CommandBuilder {
    let root = std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    let mut command =
        CommandBuilder::new(root.join(r"System32\WindowsPowerShell\v1.0\powershell.exe"));
    command.arg("-NoLogo");
    if cfg!(test) || clean {
        command.arg("-NoProfile");
    }
    command.args(["-NoExit", "-Command", POWERSHELL_PROMPT]);
    command
}

#[cfg(target_os = "linux")]
fn process_cwd(pid: u32) -> Option<PathBuf> {
    std::fs::read_link(format!("/proc/{pid}/cwd")).ok()
}

#[cfg(target_os = "macos")]
fn process_cwd(pid: u32) -> Option<PathBuf> {
    use std::{ffi::OsStr, mem::size_of, os::unix::ffi::OsStrExt as _, slice};

    let mut info = unsafe { std::mem::zeroed::<libc::proc_vnodepathinfo>() };
    let size = size_of::<libc::proc_vnodepathinfo>() as libc::c_int;
    // SAFETY: The buffer is writable and sized for PROC_PIDVNODEPATHINFO.
    let written = unsafe {
        libc::proc_pidinfo(
            pid as libc::c_int,
            libc::PROC_PIDVNODEPATHINFO,
            0,
            (&mut info as *mut libc::proc_vnodepathinfo).cast(),
            size,
        )
    };
    if written != size {
        return None;
    }
    // SAFETY: libc stores the path as MAXPATHLEN contiguous bytes behind the nested-array type.
    let bytes = unsafe {
        slice::from_raw_parts(
            info.pvi_cdir.vip_path.as_ptr().cast::<u8>(),
            libc::MAXPATHLEN as usize,
        )
    };
    let end = bytes.iter().position(|&byte| byte == 0)?;
    let path = PathBuf::from(OsStr::from_bytes(&bytes[..end]));
    path.is_absolute().then_some(path)
}

#[cfg(windows)]
const POWERSHELL_PROMPT: &str = r#"
$global:MdpeekOriginalPrompt = (Get-Command prompt).ScriptBlock
function global:prompt {
    $original = & $global:MdpeekOriginalPrompt
    $location = $ExecutionContext.SessionState.Path.CurrentLocation
    if ($location.Provider.Name -eq 'FileSystem' -and $location.ProviderPath -match '^[A-Za-z]:\\') {
        [Console]::Write(([string][char]27 + ']2;mdpeek:cwd:' + $location.ProviderPath + [char]7))
    }
    $original
}
"#;
