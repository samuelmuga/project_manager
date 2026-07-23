use regex::Regex;
use std::process::Command;

fn is_termux() -> bool {
    std::env::var("TERMUX_VERSION").is_ok()
        || std::path::Path::new("/data/data/com.termux").exists()
}

fn termux_pkg_install(packages: &[&str]) -> Result<(), Box<dyn std::error::Error>> {
    let mut args = vec!["install", "-y"];
    args.extend(packages);
    exec("pkg", &args)
}

pub fn check_command(cmd: &str) -> bool {
    Command::new(if cfg!(target_os = "windows") {
        "where"
    } else {
        "which"
    })
    .arg(cmd)
    .output()
    .map(|o| o.status.success())
    .unwrap_or(false)
}

pub fn ensure_command(cmd: &str, install_hint: &str) -> Result<(), Box<dyn std::error::Error>> {
    if !check_command(cmd) {
        eprintln!("Missing dependency: {}. {}", cmd, install_hint);
        let proceed = dialoguer::Confirm::new()
            .with_prompt(format!("Install {} now?", cmd))
            .default(false)
            .interact()?;
        if proceed {
            install_command(cmd)?;
        } else {
            return Err(format!("{} is required but not installed", cmd).into());
        }
    }
    Ok(())
}

pub fn install_command(cmd: &str) -> Result<(), Box<dyn std::error::Error>> {
    if is_termux() {
        return install_command_termux(cmd);
    }
    match cmd {
        "pnpm" => {
            if cfg!(target_os = "windows") {
                exec(
                    "powershell",
                    &[
                        "-Command",
                        "iwr https://get.pnpm.io/install.ps1 -useb | iex",
                    ],
                )?;
            } else {
                exec(
                    "sh",
                    &["-c", "curl -fsSL https://get.pnpm.io/install.sh | sh -"],
                )?;
            }
        }
        "node" | "npm" => {
            if cfg!(target_os = "windows") {
                exec("powershell", &["-Command", "winget install OpenJS.NodeJS"])?;
            } else if cfg!(target_os = "macos") {
                exec("brew", &["install", "node"])?;
            } else {
                exec(
                    "sh",
                    &[
                        "-c",
                        "curl -fsSL https://deb.nodesource.com/setup_20.x | sudo -E bash - && sudo apt-get install -y nodejs",
                    ],
                )?;
            }
        }
        "cmake" => {
            if cfg!(target_os = "windows") {
                exec("powershell", &["-Command", "winget install Kitware.CMake"])?;
            } else if cfg!(target_os = "macos") {
                exec("brew", &["install", "cmake"])?;
            } else {
                exec("sudo", &["apt-get", "install", "-y", "cmake"])?;
            }
        }
        "g++" | "gcc" => {
            if cfg!(target_os = "windows") {
                exec("powershell", &["-Command", "winget install MSYS2.MSYS2"])?;
            } else {
                exec("sudo", &["apt-get", "install", "-y", "build-essential"])?;
            }
        }
        "gradle" => {
            if cfg!(target_os = "windows") {
                exec("powershell", &["-Command", "winget install Gradle.Gradle"])?;
            } else if cfg!(target_os = "macos") {
                exec("brew", &["install", "gradle"])?;
            } else {
                exec("sudo", &["apt-get", "install", "-y", "gradle"])?;
            }
        }
        "android" | "sdkmanager" => {
            if cfg!(target_os = "windows") {
                exec(
                    "powershell",
                    &["-Command", "winget install Google.AndroidStudio"],
                )?;
            } else if cfg!(target_os = "macos") {
                exec("brew", &["install", "android-sdk"])?;
            } else {
                exec("sudo", &["apt-get", "install", "-y", "android-sdk"])?;
            }
        }
        "adb" => {
            if cfg!(target_os = "windows") {
                exec(
                    "powershell",
                    &["-Command", "winget install Google.PlatformTools"],
                )?;
            } else {
                exec("sh", &["-c", "sudo apt-get install -y adb"])?;
            }
        }
        "java" => {
            if cfg!(target_os = "windows") {
                exec("powershell", &["-Command", "winget install Oracle.JDK.21"])?;
            } else if cfg!(target_os = "macos") {
                exec("brew", &["install", "openjdk@21"])?;
            } else {
                exec("sudo", &["apt-get", "install", "-y", "openjdk-21-jdk"])?;
            }
        }
        _ => return Err(format!("Unknown install command: {}", cmd).into()),
    }
    Ok(())
}

fn install_command_termux(cmd: &str) -> Result<(), Box<dyn std::error::Error>> {
    match cmd {
        "pnpm" => {
            termux_pkg_install(&["nodejs", "npm"])?;
            exec("sh", &["-c", "npm install -g pnpm"])?;
        }
        "node" | "npm" => {
            termux_pkg_install(&["nodejs", "npm"])?;
        }
        "cmake" => {
            termux_pkg_install(&["cmake"])?;
        }
        "g++" | "gcc" => {
            termux_pkg_install(&["clang"])?;
        }
        "gradle" => {
            termux_pkg_install(&["gradle"])?;
        }
        "android" | "sdkmanager" => {
            termux_pkg_install(&["android-sdk"])?;
        }
        "adb" => {
            termux_pkg_install(&["android-tools"])?;
        }
        "java" => {
            termux_pkg_install(&["openjdk-21"])?;
        }
        _ => return Err(format!("Unknown install command: {}", cmd).into()),
    }
    Ok(())
}

pub fn exec(program: &str, args: &[&str]) -> Result<(), Box<dyn std::error::Error>> {
    let status = Command::new(program).args(args).status()?;
    if !status.success() {
        return Err(format!("{} failed with exit code: {:?}", program, status.code()).into());
    }
    Ok(())
}

pub fn check_node_version() -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("node").arg("--version").output()?;
    if output.status.success() {
        let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
        Ok(version)
    } else {
        Err("Node.js not found".into())
    }
}

pub fn check_pnpm_version() -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("pnpm").arg("--version").output()?;
    if output.status.success() {
        let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
        Ok(version)
    } else {
        Err("pnpm not found".into())
    }
}

pub fn check_cmake_version() -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("cmake").arg("--version").output()?;
    if output.status.success() {
        let version = String::from_utf8_lossy(&output.stdout)
            .lines()
            .next()
            .unwrap_or("")
            .to_string();
        Ok(version)
    } else {
        Err("CMake not found".into())
    }
}

pub fn check_gradle_version() -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("gradle").arg("--version").output()?;
    if output.status.success() {
        let text = String::from_utf8_lossy(&output.stdout);
        let re = Regex::new(r"Gradle\s+([\d.]+)").unwrap();
        if let Some(caps) = re.captures(&text) {
            return Ok(format!("Gradle {}", &caps[1]));
        }
        Ok("Gradle installed".to_string())
    } else {
        Err("Gradle not found".into())
    }
}

pub fn check_adb() -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("adb").arg("version").output()?;
    if output.status.success() {
        let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
        Ok(version)
    } else {
        Err("ADB not found".into())
    }
}

pub fn get_connected_devices() -> Vec<String> {
    let output = match Command::new("adb").args(&["devices"]).output() {
        Ok(o) => o,
        Err(_) => return vec![],
    };
    if !output.status.success() {
        return vec![];
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let mut devices = Vec::new();
    for line in text.lines().skip(1) {
        let trimmed = line.trim();
        if !trimmed.is_empty() && !trimmed.starts_with("List") {
            if let Some(device) = trimmed.split_whitespace().next() {
                devices.push(device.to_string());
            }
        }
    }
    devices
}
