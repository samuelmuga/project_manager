use std::process::Command;

pub fn main(cmd: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
    if cmd.is_empty() {
        return Ok(());
    }
    let program = &cmd[0];
    let args = &cmd[1..];
    let output = Command::new(program).args(args).output()?;
    if !output.stdout.is_empty() {
        print!("{}", String::from_utf8_lossy(&output.stdout));
    }
    if !output.stderr.is_empty() {
        eprint!("{}", String::from_utf8_lossy(&output.stderr));
    }
    Ok(())
}

pub fn stream_command(cmd: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
    if cmd.is_empty() {
        return Ok(());
    }
    let program = &cmd[0];
    let args = &cmd[1..];
    let mut child = Command::new(program).args(args).spawn()?;
    let status = child.wait()?;
    if !status.success() {
        return Err(format!(
            "Command failed with exit code: {}",
            status.code().unwrap_or(-1)
        )
        .into());
    }
    Ok(())
}
