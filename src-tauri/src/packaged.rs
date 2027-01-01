use std::ffi::OsString;
use std::process::Command;

const WORD: &str = "worker";
const ENGINE: &str = if cfg!(windows) { "formsculpt-engine.exe" } else { "formsculpt-engine" };

/// `formsculpt worker ...` is the engine beside this program, run with no window: an AppImage has no other way in.
pub fn command_line() -> Option<i32> {
    let mut args = std::env::args_os().skip(1);
    if args.next()? != WORD {
        return None;
    }
    Some(hand_over(args.collect()))
}

fn hand_over(rest: Vec<OsString>) -> i32 {
    let Ok(exe) = std::env::current_exe() else {
        eprintln!("formsculpt: cannot tell where the program is.");
        return 1;
    };
    let mut command = Command::new(exe.with_file_name(ENGINE));
    command.arg(WORD).args(rest);
    run(command)
}

#[cfg(unix)]
fn run(mut command: Command) -> i32 {
    use std::os::unix::process::CommandExt;
    let error = command.exec();
    eprintln!("formsculpt: the engine could not start: {error}");
    1
}

#[cfg(windows)]
fn run(mut command: Command) -> i32 {
    use std::os::windows::process::CommandExt;
    command.creation_flags(0x0800_0000);
    match command.status() {
        Ok(status) => status.code().unwrap_or(1),
        Err(error) => {
            eprintln!("formsculpt: the engine could not start: {error}");
            1
        }
    }
}
