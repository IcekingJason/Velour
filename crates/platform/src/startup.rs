//! Starting Velour with Windows at high priority.
//!
//! Standard autostart is a `Run` value in the current user's registry, written by the shell. High priority autostart is
//! a per-user Task Scheduler task with a logon trigger, a high scheduling priority and no battery, idle or
//! execution-limit restrictions. The task runs this program with [`HIGH_ARGS`], which raises its process priority
//! class. It stays a normal, non-elevated program: no administrator rights are needed, and programs started from
//! Velour keep the user's ordinary rights. No background service is installed: the interface has to live in the
//! user's session.
use std::path::Path;
use windows::core::{BSTR, Interface, Result};
use windows::Win32::Foundation::VARIANT_TRUE;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
use windows::Win32::System::TaskScheduler::*;
use windows::Win32::System::Threading::{GetCurrentProcess, SetPriorityClass, HIGH_PRIORITY_CLASS};
use windows::Win32::System::Variant::VARIANT;

/// The Task Scheduler task shown in Task Scheduler's library root.
pub const TASK_NAME: &str = "Velour Autostart";
/// Passed by the high-priority task, and accepted by the program as an ordinary start with high process priority.
pub const HIGH_ARGS: &str = "--startup-high";

/// How Velour starts with Windows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// Do not start with Windows.
    #[default]
    Off,
    /// The ordinary per-user `Run` entry, started by Explorer at sign-in with ordinary rights.
    Standard,
    /// A logon task with a high scheduling priority, no startup delay and a high process priority class.
    High,
}

impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Off => "off",
            Mode::Standard => "standard",
            Mode::High => "high",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "off" | "0" | "none" => Some(Mode::Off),
            "standard" | "normal" | "on" | "1" => Some(Mode::Standard),
            "high" | "2" => Some(Mode::High),
            _ => None,
        }
    }
}

/// Raise this process to the high priority class. Called when the high-priority logon task starts the program.
pub fn high_priority() {
    unsafe {
        let _ = SetPriorityClass(GetCurrentProcess(), HIGH_PRIORITY_CLASS);
    }
}

struct Tasks {
    service: ITaskService,
    root: ITaskFolder,
}

/// Connect to the local Task Scheduler and open its root folder.
fn tasks() -> Result<Tasks> {
    unsafe {
        // The shell's main thread already has an apartment; a CLI call usually has none. S_FALSE and a different
        // existing apartment are both fine: COM is already usable there.
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let service: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
        let empty = VARIANT::default();
        service.Connect(&empty, &empty, &empty, &empty)?;
        let root = service.GetFolder(&BSTR::from("\\"))?;
        Ok(Tasks { service, root })
    }
}

/// Whether the high-priority task is registered and enabled.
pub fn task_installed() -> bool {
    let Ok(t) = tasks() else { return false };
    unsafe {
        t.root
            .GetTask(&BSTR::from(TASK_NAME))
            .and_then(|task| task.Enabled())
            .map(|enabled| enabled.as_bool())
            .unwrap_or(false)
    }
}

/// The program the high-priority task runs, if it is registered and enabled.
pub fn task_path() -> Option<std::path::PathBuf> {
    let t = tasks().ok()?;
    unsafe {
        let registered = t.root.GetTask(&BSTR::from(TASK_NAME)).ok()?;
        if !registered.Enabled().ok()?.as_bool() {
            return None;
        }
        let definition = registered.Definition().ok()?;
        let actions = definition.Actions().ok()?;
        let mut count = 0i32;
        actions.Count(&mut count).ok()?;
        for i in 1..=count {
            let Ok(action) = actions.get_Item(i) else { continue };
            let Ok(exec) = action.cast::<IExecAction>() else { continue };
            let mut path = BSTR::new();
            if exec.Path(&mut path).is_ok() && !path.is_empty() {
                return Some(std::path::PathBuf::from(path.to_string()));
            }
        }
        None
    }
}

/// Create or replace the high-priority logon task for this user, running `exe` with `HIGH_ARGS`.
pub fn set_task(exe: &Path) -> Result<()> {
    let t = tasks()?;
    unsafe {
        let definition = t.service.NewTask(0)?;
        let info = definition.RegistrationInfo()?;
        let _ = info.SetAuthor(&BSTR::from("Velour"));
        let _ = info.SetDescription(&BSTR::from("Start Velour at sign-in with high priority"));

        let triggers = definition.Triggers()?;
        let trigger = triggers.Create(TASK_TRIGGER_LOGON)?;
        let logon: ILogonTrigger = trigger.cast()?;
        if let Some(sid) = crate::util::own_sid() {
            let sid = BSTR::from(sid);
            let _ = logon.SetUserId(&sid);
            let _ = logon.SetDelay(&BSTR::from("PT0S"));
        }
        logon.SetEnabled(VARIANT_TRUE)?;

        let principal = definition.Principal()?;
        if let Some(sid) = crate::util::own_sid() {
            principal.SetUserId(&BSTR::from(sid))?;
        }
        principal.SetLogonType(TASK_LOGON_INTERACTIVE_TOKEN)?;
        // Ordinary user rights: starting apps from an elevated shell would make all of them administrators too.
        principal.SetRunLevel(TASK_RUNLEVEL_LUA)?;

        let settings = definition.Settings()?;
        settings.SetMultipleInstances(TASK_INSTANCES_IGNORE_NEW)?;
        settings.SetDisallowStartIfOnBatteries(false.into())?;
        settings.SetStopIfGoingOnBatteries(false.into())?;
        settings.SetStartWhenAvailable(true.into())?;
        settings.SetExecutionTimeLimit(&BSTR::from("PT0S"))?;
        settings.SetPriority(4)?;
        settings.SetEnabled(VARIANT_TRUE)?;

        let actions = definition.Actions()?;
        let action = actions.Create(TASK_ACTION_EXEC)?;
        let exec: IExecAction = action.cast()?;
        let program = exe.to_string_lossy().into_owned();
        exec.SetPath(&BSTR::from(program))?;
        exec.SetArguments(&BSTR::from(HIGH_ARGS))?;
        if let Some(dir) = exe.parent().filter(|d| !d.as_os_str().is_empty()) {
            let _ = exec.SetWorkingDirectory(&BSTR::from(dir.to_string_lossy().into_owned()));
        }

        let empty = VARIANT::default();
        t.root.RegisterTaskDefinition(&BSTR::from(TASK_NAME), &definition, TASK_CREATE_OR_UPDATE.0, &empty, &empty, TASK_LOGON_INTERACTIVE_TOKEN, &empty)?;
        Ok(())
    }
}

/// Remove the high-priority logon task if it exists.
pub fn remove_task() -> Result<()> {
    let t = tasks()?;
    unsafe {
        if t.root.GetTask(&BSTR::from(TASK_NAME)).is_ok() {
            t.root.DeleteTask(&BSTR::from(TASK_NAME), 0)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Mode;

    #[test]
    fn parses_modes_for_the_command_line() {
        assert_eq!(Mode::parse(" off "), Some(Mode::Off));
        assert_eq!(Mode::parse("standard"), Some(Mode::Standard));
        assert_eq!(Mode::parse("ON"), Some(Mode::Standard));
        assert_eq!(Mode::parse("high"), Some(Mode::High));
        assert_eq!(Mode::parse("sometimes"), None);
        assert_eq!(Mode::parse("elevated"), None);
        assert_eq!(Mode::default(), Mode::Off);
    }
}
