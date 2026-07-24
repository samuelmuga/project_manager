use crate::process::stream_command;
use crate::project::{
    ANDROID_TEMPLATES, C_TEMPLATES, CPP_TEMPLATES, JS_TEMPLATES, ProjectType, TS_TEMPLATES,
    detect_project_type, scaffold_project,
};
use crate::utils::*;
use clap::{Parser, Subcommand};
use dialoguer::{Input, Select};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::process::Command;

#[derive(Parser, Debug)]
#[command(name = "project_manager")]
#[command(
    about = "A multi-language project manager for scaffolding, building, and debugging projects.",
    long_about = Some(
        "project_manager simplifies cross-language development workflows.\n\n\
         Supported languages: JavaScript, TypeScript, C, C++, Android/Kotlin, and Rust.\n\n\
         Use subcommands to initialize projects, create new ones from templates, build,\n\
         run commands, and debug across all supported ecosystems."
    )
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    #[command(about = "Initialize the project manager environment and configuration.")]
    Init,

    #[command(about = "Run a shell command within the project environment.", long_about = Some(
        "Executes the provided command using the project's configured toolchain.\n\n\
         Example:\n  \
         project_manager run npm test\n  \
         project_manager run cargo check"
    ))]
    Run {
        #[arg(help = "The command and its arguments to execute.")]
        cmd: Vec<String>,
    },

    #[command(about = "Read or write project configuration values.", long_about = Some(
        "Manages project configuration stored in project_manager.json.\n\n\
         When only KEY is provided, displays its current value.\n\
         When both KEY and VALUE are provided, sets the configuration value."
    ))]
    Config {
        #[arg(help = "The configuration key to read or write.")]
        key: Option<String>,
        #[arg(help = "The value to assign to the configuration key.")]
        value: Option<String>,
    },

    #[command(about = "Create a new project from a template.", long_about = Some(
        "Scaffolds a new project directory with the specified name and template.\n\n\
         Supported types: js, ts, cpp, c, android\n\n\
         If --type or --template are omitted, you will be prompted interactively.\n\n\
         Examples:\n  \
         project_manager create my-app --type js\n  \
         project_manager create my-lib --type cpp --template static-lib\n  \
         project_manager create --list-templates"
    ))]
    Create {
        #[arg(help = "The name of the project directory to create.")]
        name: Option<String>,

        #[arg(short, long, help = "Project language type (js, ts, cpp, c, android).")]
        r#type: Option<String>,

        #[arg(help = "Template name to use for the selected project type.")]
        template: Option<String>,

        #[arg(long, help = "List all available templates for every supported type.")]
        list_templates: bool,
    },

    #[command(about = "Build the current project.", long_about = Some(
        "Detects the project type in the current directory and builds it.\n\n\
         Supported build flows:\n  \
         - JS/TS: pnpm install && pnpm run build (with --release for production)\n  \
         - C/C++: CMake configure && cmake --build .\n  \
         - Android: ./gradlew assembleDebug\n  \
         - Rust: cargo build [--release]\n\n\
         Example:\n  \
         project_manager build --release"
    ))]
    Build {
        #[arg(short, long, help = "Build the project in release mode where supported.")]
        release: bool,
    },

    #[command(about = "Debug the current project.", long_about = Some(
        "Starts a debugger for the project in the current directory.\n\n\
         Supported debug flows:\n  \
         - JS/TS: Node.js --inspect on a default or custom port\n  \
         - C/C++: GDB (requires gdb)\n  \
         - Android: JDWP forward over ADB to a connected device\n  \
         - Rust: rust-gdb or lldb\n\n\
         Example:\n  \
         project_manager debug --port 9229"
    ))]
    Debug {
        #[arg(short, long, help = "Port number for the debugger to listen on.")]
        port: Option<u16>,
    },
}

#[derive(Debug, Deserialize)]
pub struct Conf {
    pub bool_cmd: Vec<String>,
    pub opt_cmd: Vec<String>,
    pub key_val_cmd: HashMap<String, String>,
}

pub fn load_config(path: &str) -> std::io::Result<Conf> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let config = serde_json::from_reader(reader)?;
    Ok(config)
}

pub fn cli() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Init => {
            println!("Project initialized.");
        }
        Commands::Run { cmd } => {
            if let Err(e) = crate::process::main(cmd) {
                eprintln!("Error: {}", e);
            }
        }
        Commands::Config { key, value } => match (key, value) {
            (Some(k), Some(v)) => println!("Set {}={}", k, v),
            (Some(k), None) => println!("Get {}", k),
            _ => println!("Usage: config <key> [value]"),
        },
        Commands::Create {
            name,
            r#type,
            template,
            list_templates,
        } => {
            if list_templates {
                list_all_templates();
                return;
            }
            let project_name = match name {
                Some(n) => n,
                None => {
                    let input: String = Input::new()
                        .with_prompt("Project name")
                        .default("my_project".into())
                        .interact_text()
                        .unwrap_or_else(|_| "my_project".to_string());
                    input
                }
            };

            let project_type = match r#type {
                Some(t) => match t.to_lowercase().as_str() {
                    "js" | "javascript" => ProjectType::JavaScript,
                    "ts" | "typescript" => ProjectType::TypeScript,
                    "cpp" | "c++" => ProjectType::Cpp,
                    "c" => ProjectType::C,
                    "android" | "kotlin" => ProjectType::Android,
                    _ => {
                        eprintln!("Unknown type: {}. Use js, ts, cpp, c, or android.", t);
                        return;
                    }
                },
                None => select_project_type(),
            };

            let templates = match project_type {
                ProjectType::JavaScript => JS_TEMPLATES,
                ProjectType::TypeScript => TS_TEMPLATES,
                ProjectType::Cpp => CPP_TEMPLATES,
                ProjectType::C => C_TEMPLATES,
                ProjectType::Android => ANDROID_TEMPLATES,
                _ => {
                    eprintln!("Please specify type with --type");
                    return;
                }
            };

            let selected_template = match template {
                Some(t) => {
                    if !templates.iter().any(|tmpl| tmpl.name == t) {
                        eprintln!("Template {} not found for this project type", t);
                        return;
                    }
                    t
                }
                None => {
                    let selection = Select::new()
                        .with_prompt("Select template")
                        .items(&templates.iter().map(|t| t.description).collect::<Vec<_>>())
                        .interact()
                        .unwrap_or(0);
                    templates[selection].name.to_string()
                }
            };

            println!(
                "Creating {} project: {} with template '{}'",
                format!("{:?}", project_type).replace("\"", ""),
                project_name,
                selected_template
            );

            if let Err(e) = scaffold_project(&project_name, &selected_template, project_type) {
                eprintln!("Error creating project: {}", e);
            } else {
                println!("Project created successfully!");
                print_next_steps(&project_name, project_type);
            }
        }
        Commands::Build { release } => {
            let project_type = detect_project_type(".");
            println!("Detected project type: {:?}", project_type);

            match project_type {
                ProjectType::JavaScript | ProjectType::TypeScript => build_js_ts(release),
                ProjectType::Cpp | ProjectType::C => build_cpp_c(release),
                ProjectType::Android => build_android(),
                ProjectType::Rust => build_rust(release),
                ProjectType::Unknown => eprintln!("Unknown project type. Cannot build."),
            }
        }
        Commands::Debug { port } => {
            let project_type = detect_project_type(".");
            println!("Detected project type: {:?}", project_type);

            match project_type {
                ProjectType::JavaScript | ProjectType::TypeScript => debug_js_ts(port),
                ProjectType::Cpp | ProjectType::C => debug_cpp_c(port),
                ProjectType::Android => debug_android(port),
                ProjectType::Rust => debug_rust(port),
                ProjectType::Unknown => eprintln!("Unknown project type. Cannot debug."),
            }
        }
    }
}

fn select_project_type() -> ProjectType {
    let items = vec![
        "JavaScript (JS/Node.js)",
        "TypeScript (TS/Node.js)",
        "C++ (CMake)",
        "C (CMake)",
        "Android / Kotlin (Gradle)",
    ];
    let selection = Select::new()
        .with_prompt("Select project type")
        .items(&items)
        .default(0)
        .interact()
        .unwrap_or(0);
    match selection {
        0 => ProjectType::JavaScript,
        1 => ProjectType::TypeScript,
        2 => ProjectType::Cpp,
        3 => ProjectType::C,
        4 => ProjectType::Android,
        _ => ProjectType::Unknown,
    }
}

fn list_all_templates() {
    println!("JavaScript templates:");
    for t in JS_TEMPLATES {
        println!("  - {}: {}", t.name, t.description);
    }
    println!("\nTypeScript templates:");
    for t in TS_TEMPLATES {
        println!("  - {}: {}", t.name, t.description);
    }
    println!("\nC++ templates:");
    for t in CPP_TEMPLATES {
        println!("  - {}: {}", t.name, t.description);
    }
    println!("\nC templates:");
    for t in C_TEMPLATES {
        println!("  - {}: {}", t.name, t.description);
    }
    println!("\nAndroid/Kotlin templates:");
    for t in ANDROID_TEMPLATES {
        println!("  - {}: {}", t.name, t.description);
    }
}

fn print_next_steps(name: &str, project_type: ProjectType) {
    match project_type {
        ProjectType::JavaScript => {
            println!("\nNext steps:");
            println!("  cd {}", name);
            println!("  pnpm install");
            println!("  pnpm run dev   # or pnpm run build");
        }
        ProjectType::TypeScript => {
            println!("\nNext steps:");
            println!("  cd {}", name);
            println!("  pnpm install");
            println!("  pnpm run dev   # or pnpm run build");
        }
        ProjectType::Cpp | ProjectType::C => {
            println!("\nNext steps:");
            println!("  cd {}", name);
            println!("  mkdir build && cd build");
            println!("  cmake ..");
            println!("  cmake --build .");
        }
        ProjectType::Android => {
            println!("\nNext steps:");
            println!("  cd {}", name);
            println!("  ./gradlew assembleDebug   # Generate APK");
            println!("  adb install app/build/outputs/apk/debug/app-debug.apk");
        }
        _ => {}
    }
}

fn build_js_ts(release: bool) {
    if ensure_command("pnpm", "Install Node.js from https://nodejs.org").is_err() {
        return;
    }
    if ensure_command("node", "Install Node.js from https://nodejs.org").is_err() {
        return;
    }

    println!("Installing dependencies...");
    if let Err(e) = stream_command(vec!["pnpm".into(), "install".into()]) {
        eprintln!("pnpm install failed: {}", e);
        return;
    }

    if release {
        println!("Building for production...");
        if let Err(e) = stream_command(vec!["pnpm".into(), "run".into(), "build".into()]) {
            eprintln!("Build failed: {}", e);
        }
    } else {
        println!("Running dev server...");
        if let Err(e) = stream_command(vec!["pnpm".into(), "run".into(), "dev".into()]) {
            eprintln!("Dev server failed: {}", e);
        }
    }
}

fn build_cpp_c(release: bool) {
    if ensure_command("cmake", "Install CMake from https://cmake.org").is_err() {
        return;
    }
    if ensure_command("g++", "Install GCC/G++ (build-essential on Linux)").is_err() {
        return;
    }

    println!("Running CMake...");
    let build_type = if release { "Release" } else { "Debug" };
    if let Err(e) = stream_command(vec![
        "cmake".into(),
        "-B".into(),
        "build".into(),
        format!("-DCMAKE_BUILD_TYPE={}", build_type),
    ]) {
        eprintln!("CMake configuration failed: {}", e);
        return;
    }

    println!("Building...");
    if let Err(e) = stream_command(vec!["cmake".into(), "--build".into(), "build".into()]) {
        eprintln!("Build failed: {}", e);
    }
}

fn build_android() {
    if ensure_command("java", "Install JDK 21 from https://adoptium.net").is_err() {
        return;
    }
    if ensure_command("gradle", "Install Gradle from https://gradle.org").is_err() {
        return;
    }
    if ensure_command("adb", "Install Android SDK Platform Tools").is_err() {
        return;
    }

    println!("Building Android project...");

    if let Err(e) = stream_command(vec!["gradle".into(), ":app:assembleDebug".into()]) {
        eprintln!("Gradle build failed: {}", e);
    }
}

fn build_rust(release: bool) {
    if release {
        stream_command(vec!["cargo".into(), "build".into(), "--release".into()]).ok();
    } else {
        stream_command(vec!["cargo".into(), "build".into()]).ok();
    }
}

fn debug_js_ts(port: Option<u16>) {
    if ensure_command("pnpm", "Install Node.js from https://nodejs.org").is_err() {
        return;
    }
    if ensure_command("node", "Install Node.js from https://nodejs.org").is_err() {
        return;
    }

    let port = port.unwrap_or(9229);
    println!("Starting Node.js debugger on port {}...", port);
    println!("Open Chrome DevTools: chrome://inspect or use --inspect flag");
    stream_command(
        vec![
            "node".into(),
            "--inspect=127.0.0.1:".into(),
            port.to_string(),
            detect_entry_point("."),
        ]
        .into(),
    )
    .ok();
}

fn debug_cpp_c(port: Option<u16>) {
    if ensure_command("gdb", "Install GDB (build-essential on Linux)").is_err() {
        return;
    }

    let port = port.unwrap_or(1234);
    println!("Starting GDB server on port {}...", port);
    println!("Connect with: gdb {}", detect_binary_name());
    stream_command(vec!["gdb".into(), "--interpreter=mi2".into()]).ok();
}

fn debug_android(port: Option<u16>) {
    if ensure_command("adb", "Install Android SDK Platform Tools").is_err() {
        return;
    }

    let devices = get_connected_devices();
    if devices.is_empty() {
        eprintln!(
            "No Android devices connected. Please connect a device via USB and enable USB debugging."
        );
        eprintln!("Enable Developer Options: Settings > About phone > Tap Build number 7 times");
        eprintln!("Enable USB Debugging: Settings > Developer options > USB debugging");
        return;
    }

    let device = if devices.len() == 1 {
        &devices[0]
    } else {
        let selection = Select::new()
            .with_prompt("Select device")
            .items(&devices)
            .interact()
            .unwrap_or(0);
        &devices[selection]
    };

    let port = port.unwrap_or(5037);
    println!("Debugging on device: {}", device);
    println!("Forwarding JDWP port...");

    let mut forward_cmd = vec!["adb".into(), "-s".into(), device.clone(), "forward".into()];
    forward_cmd.extend(vec![
        "tcp:".into(),
        port.to_string(),
        "jdwp:".into(),
        process_id().unwrap_or(1).to_string(),
    ]);
    if let Err(e) = stream_command(forward_cmd) {
        eprintln!("ADB forward failed: {}", e);
        return;
    }

    println!("Connected JDWP on port {}", port);
    println!(
        "Attach jdwp or Android Studio to tcp:{}:{}",
        "localhost", port
    );
}

fn debug_rust(port: Option<u16>) {
    let port = port.unwrap_or(1234);
    println!("Starting rust-gdb or lldb on port {}...", port);
    stream_command(vec!["gdb".into(), "--interpreter=mi2".into()]).ok();
}

fn detect_entry_point(dir: &str) -> String {
    let p = std::path::Path::new(dir);
    if p.join("index.js").exists() {
        return "index.js".to_string();
    }
    if p.join("main.js").exists() {
        return "main.js".to_string();
    }
    if p.join("app.js").exists() {
        return "app.js".to_string();
    }
    if p.join("index.ts").exists() {
        return "index.ts".to_string();
    }
    if p.join("main.ts").exists() {
        return "main.ts".to_string();
    }
    "index.js".to_string()
}

fn detect_binary_name() -> String {
    let p = std::path::Path::new(".");
    if let Ok(content) = std::fs::read_to_string(p.join("CMakeLists.txt")) {
        for line in content.lines() {
            if line.trim().starts_with("project(") {
                let name = line
                    .trim()
                    .trim_start_matches("project(")
                    .trim_end_matches(')')
                    .split_whitespace()
                    .next()
                    .unwrap_or("app");
                return name.to_string();
            }
        }
    }
    "app".to_string()
}

fn process_id() -> Option<u32> {
    let output = Command::new("adb")
        .args(&["shell", "pidof", "-s", "com.example.app"])
        .output()
        .ok()?;
    if output.status.success() {
        let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
        text.parse().ok()
    } else {
        None
    }
}
