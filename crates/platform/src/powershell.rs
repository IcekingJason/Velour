//! Running one PowerShell command away from the interface, and bringing back what it printed.
use crate::web::decode_text;
use std::io::Read;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

/// How long a command may take before it is killed. A shell must not hang on a script that waits for input.
pub const TIMEOUT: Duration = Duration::from_secs(10);

/// Runs `cmd` with no window and returns what it wrote to standard output (or the error it wrote).
/// `Err` when it could not start, ran too long, or failed without printing anything.
pub fn run(cmd: &str, timeout: Duration) -> Result<String, String> {
    let script = format!("$ProgressPreference = 'SilentlyContinue'; [Console]::OutputEncoding = [System.Text.Encoding]::UTF8; {cmd}");
    let mut child = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &script])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW.0)
        .spawn()
        .map_err(|e| format!("PowerShell did not start: {e}"))?;
    let out = child.stdout.take();
    let err = child.stderr.take();
    let read = |pipe: Option<Box<dyn Read + Send>>| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            if let Some(mut p) = pipe {
                let _ = p.read_to_end(&mut buf);
            }
            buf
        })
    };
    let (out, err) = (read(out.map(|p| Box::new(p) as Box<dyn Read + Send>)), read(err.map(|p| Box::new(p) as Box<dyn Read + Send>)));
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) if start.elapsed() > timeout => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("The command took too long and was stopped".into());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(15)),
            Err(e) => {
                let _ = child.kill();
                return Err(format!("PowerShell stopped answering: {e}"));
            }
        }
    };
    let stdout = decode_text(&out.join().unwrap_or_default());
    let stderr = decode_text(&err.join().unwrap_or_default());
    let stdout = stdout.trim_end().to_string();
    let stderr = stderr.trim_end().to_string();
    if !stdout.is_empty() {
        // A command may print and complain; both are worth seeing.
        return Ok(if stderr.is_empty() { stdout } else { format!("{stdout}\n{stderr}") });
    }
    if !stderr.is_empty() {
        return Err(stderr);
    }
    if status.success() {
        Ok(String::new())
    } else {
        Err(format!("The command failed ({})", status.code().unwrap_or(-1)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prints_and_fails() {
        let Ok(out) = run("Write-Output 'hello'", TIMEOUT) else { return };
        assert_eq!(out, "hello");
        assert!(run("Write-Error 'nope'; exit 1", TIMEOUT).is_err());
        assert!(run("Start-Sleep -Seconds 5", Duration::from_millis(200)).is_err());
    }
}
