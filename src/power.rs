use std::process::{Child, Command, Stdio};

pub fn parse_lid_state(output: &str) -> Result<bool, String> {
    for line in output.lines() {
        let mut words = line.split_whitespace();
        if matches!(words.next(), Some("SleepDisabled" | "disablesleep")) {
            return match words.next() {
                Some("0") => Ok(false),
                Some("1") => Ok(true),
                _ => Err("macOS returned an unrecognized sleep setting.".into()),
            };
        }
    }
    Err("macOS did not report the SleepDisabled setting. Run pmset -g to inspect it.".into())
}

pub fn lid_state() -> Result<bool, String> {
    let output = Command::new("/usr/bin/pmset")
        .arg("-g")
        .output()
        .map_err(|e| format!("Could not read power settings: {e}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    parse_lid_state(&String::from_utf8_lossy(&output.stdout))
}

#[derive(Debug, PartialEq, Eq)]
pub enum LidChange {
    Applied(bool),
    Cancelled,
}

pub fn set_lid_state(disabled: bool) -> Result<LidChange, String> {
    // Only fixed literals enter the privileged shell. No password is collected or stored.
    let script = if disabled {
        r#"do shell script "/usr/bin/pmset -a disablesleep 1" with administrator privileges with prompt "Lid & Coffee wants to keep this Mac awake with the lid closed.""#
    } else {
        r#"do shell script "/usr/bin/pmset -a disablesleep 0" with administrator privileges with prompt "Lid & Coffee wants to restore normal Mac sleep.""#
    };
    let output = Command::new("/usr/bin/osascript")
        .args(["-e", script])
        .output()
        .map_err(|e| format!("Could not request administrator authorization: {e}"))?;
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        if error.contains("(-128)") {
            return Ok(LidChange::Cancelled);
        }
        return Err(format!("The lid setting was not changed. {error}"));
    }
    let actual = lid_state()?;
    if actual != disabled {
        return Err("macOS did not apply the requested lid setting. Try the switch again.".into());
    }
    Ok(LidChange::Applied(actual))
}

#[derive(Default)]
pub struct Coffee {
    child: Option<Child>,
}

impl Coffee {
    pub fn is_running(&mut self) -> bool {
        // Keep ownership on a wait error so a later stop can still clean up the process.
        let running = self
            .child
            .as_mut()
            .is_some_and(|child| !matches!(child.try_wait(), Ok(Some(_))));
        if !running {
            self.child.take();
        }
        running
    }

    pub fn start(&mut self) -> Result<(), String> {
        if self.is_running() {
            return Ok(());
        }
        // -w also releases assertions if the app crashes or is force-quit.
        self.child = Some(
            Command::new("/usr/bin/caffeinate")
                .args(["-dims", "-w", &std::process::id().to_string()])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| format!("Could not start caffeinate: {e}"))?,
        );
        Ok(())
    }

    pub fn stop(&mut self) -> Result<(), String> {
        if let Some(child) = self.child.as_mut() {
            if child.try_wait().map_err(|e| e.to_string())?.is_none() {
                child
                    .kill()
                    .map_err(|e| format!("Could not stop caffeinate: {e}"))?;
            }
            child.wait().map_err(|e| e.to_string())?;
            self.child.take();
        }
        Ok(())
    }
}

impl Drop for Coffee {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_system_wide_state_not_idle_sleep_timer() {
        assert_eq!(
            parse_lid_state("System-wide power settings:\n SleepDisabled\t\t1\n sleep 0"),
            Ok(true)
        );
        assert_eq!(parse_lid_state("SleepDisabled 0\n sleep 1"), Ok(false));
        assert_eq!(parse_lid_state(" disablesleep 1"), Ok(true));
    }

    #[test]
    fn refuses_missing_or_invalid_settings() {
        for output in [
            "sleep 0",
            "SleepDisabled",
            "SleepDisabled 2",
            "",
            "OtherSleepDisabled 1",
        ] {
            assert!(parse_lid_state(output).is_err());
        }
    }

    #[test]
    fn owns_one_caffeinate_process_and_reaps_it() {
        let mut coffee = Coffee::default();
        assert!(!coffee.is_running());
        coffee.start().unwrap();
        let pid = coffee.child.as_ref().unwrap().id();
        coffee.start().unwrap();
        assert_eq!(coffee.child.as_ref().unwrap().id(), pid);
        assert!(coffee.is_running());
        coffee.stop().unwrap();
        assert!(!coffee.is_running());
        coffee.stop().unwrap();
    }

    #[test]
    fn detects_an_externally_stopped_caffeinate() {
        let mut coffee = Coffee::default();
        coffee.start().unwrap();
        coffee.child.as_mut().unwrap().kill().unwrap();
        coffee.child.as_mut().unwrap().wait().unwrap();
        assert!(!coffee.is_running());
    }
}
