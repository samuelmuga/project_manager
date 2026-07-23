use regex::Regex;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ProjectType {
    JavaScript,
    TypeScript,
    Cpp,
    C,
    Android,
    Rust,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct ProjectTemplate {
    pub name: &'static str,
    pub description: &'static str,
}

pub const JS_TEMPLATES: &[ProjectTemplate] = &[
    ProjectTemplate {
        name: "basic",
        description: "Basic JS project with package.json",
    },
    ProjectTemplate {
        name: "node",
        description: "Node.js CLI project",
    },
    ProjectTemplate {
        name: "express",
        description: "Express.js web server",
    },
    ProjectTemplate {
        name: "vite",
        description: "Vite project with build support",
    },
];

pub const TS_TEMPLATES: &[ProjectTemplate] = &[
    ProjectTemplate {
        name: "basic",
        description: "Basic TypeScript project",
    },
    ProjectTemplate {
        name: "node",
        description: "Node.js TypeScript project",
    },
    ProjectTemplate {
        name: "react",
        description: "React + TypeScript",
    },
    ProjectTemplate {
        name: "vite",
        description: "Vite + TypeScript project",
    },
];

pub const CPP_TEMPLATES: &[ProjectTemplate] = &[
    ProjectTemplate {
        name: "basic",
        description: "Basic C++ project with CMake",
    },
    ProjectTemplate {
        name: "lib",
        description: "C++ library project",
    },
    ProjectTemplate {
        name: "exec",
        description: "C++ executable project",
    },
];

pub const C_TEMPLATES: &[ProjectTemplate] = &[
    ProjectTemplate {
        name: "basic",
        description: "Basic C project with CMake",
    },
    ProjectTemplate {
        name: "lib",
        description: "C library project",
    },
    ProjectTemplate {
        name: "exec",
        description: "C executable project",
    },
];

pub const ANDROID_TEMPLATES: &[ProjectTemplate] = &[
    ProjectTemplate {
        name: "basic",
        description: "Basic Android app with Kotlin",
    },
    ProjectTemplate {
        name: "compose",
        description: "Jetpack Compose app",
    },
    ProjectTemplate {
        name: "mvvm",
        description: "MVVM architecture app",
    },
];

pub fn detect_project_type(path: &str) -> ProjectType {
    let p = Path::new(path);

    if p.join("package.json").exists() {
        if let Ok(content) = fs::read_to_string(p.join("package.json")) {
            if content.contains("\"type\": \"module\"") {
                return ProjectType::JavaScript;
            }
        }
        if p.join("tsconfig.json").exists() {
            return ProjectType::TypeScript;
        }
        if p.join("node_modules").exists() {
            return ProjectType::JavaScript;
        }
        return ProjectType::JavaScript;
    }

    if p.join("tsconfig.json").exists() {
        return ProjectType::TypeScript;
    }

    if p.join("CMakeLists.txt").exists() {
        let cmake = fs::read_to_string(p.join("CMakeLists.txt")).unwrap_or_default();
        let cpp_regex = Regex::new(r"(?i)\.cpp|\.cxx|enable_language\(\s*CXX\s*\)").unwrap();
        let c_regex = Regex::new(r"(?i)enable_language\(\s*C\s*\)|\.c\b").unwrap();

        let has_cpp = p.join("src").join("main.cpp").exists()
            || p.join("src").join("main.cxx").exists()
            || cpp_regex.is_match(&cmake);
        let has_c = p.join("src").join("main.c").exists() || c_regex.is_match(&cmake);

        if has_cpp && !has_c {
            return ProjectType::Cpp;
        } else if has_c && !has_cpp {
            return ProjectType::C;
        } else if has_cpp {
            return ProjectType::Cpp;
        }
        return ProjectType::Cpp;
    }

    if p.join("app").exists() && p.join("app").join("build.gradle").exists() {
        return ProjectType::Android;
    }

    if p.join("build.gradle").exists() || p.join("build.gradle.kts").exists() {
        return ProjectType::Android;
    }

    if p.join("Cargo.toml").exists() {
        return ProjectType::Rust;
    }

    ProjectType::Unknown
}

pub fn scaffold_project(
    name: &str,
    template: &str,
    project_type: ProjectType,
) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(name)?;
    match project_type {
        ProjectType::JavaScript => scaffold_js(name, template)?,
        ProjectType::TypeScript => scaffold_ts(name, template)?,
        ProjectType::Cpp => scaffold_cpp(name, template)?,
        ProjectType::C => scaffold_c(name, template)?,
        ProjectType::Android => scaffold_android(name, template)?,
        _ => return Err("Unsupported project type".into()),
    }
    Ok(())
}

fn scaffold_js(name: &str, template: &str) -> Result<(), Box<dyn std::error::Error>> {
    let pkg = match template {
        "basic" => format!(
            r#"{{"name":"{}","version":"1.0.0","main":"index.js"}}"#,
            name
        ),
        "node" => format!(
            r#"{{"name":"{}","version":"1.0.0","bin":{{"{}":"cli.js"}}}}"#,
            name, name
        ),
        _ => format!(
            r#"{{"name":"{}","version":"1.0.0","main":"index.js"}}"#,
            name
        ),
    };
    fs::write(format!("{}/package.json", name), pkg)?;
    fs::write(
        format!("{}/index.js", name),
        match template {
            "express" => {
                r#"const express = require('express'); const app = express(); app.get('/', (req, res) => res.send('Hello')); app.listen(3000);"#
            }
            "vite" => r#"import { createApp } from 'vue'; createApp({}).mount('#app')"#,
            _ => "console.log('Hello World');",
        },
    )?;
    Ok(())
}

fn scaffold_ts(name: &str, template: &str) -> Result<(), Box<dyn std::error::Error>> {
    let pkg = match template {
        "basic" => format!(r#"{{"name":"{}","version":"1.0.0"}}"#, name),
        "node" => format!(
            r#"{{"name":"{}","version":"1.0.0","bin":{{"{}":"dist/cli.js"}}}}"#,
            name, name
        ),
        _ => format!(r#"{{"name":"{}","version":"1.0.0"}}"#, name),
    };
    fs::write(format!("{}/package.json", name), pkg)?;
    fs::write(
        format!("{}/tsconfig.json", name),
        r#"{"compilerOptions":{"target":"ES2020","module":"commonjs","strict":true,"outDir":"./dist"}}"#,
    )?;
    fs::write(
        format!("{}/src/index.ts", name),
        match template {
            "react" => "import React from 'react'; export default () => <div>Hello</div>;",
            "vite" => "import { createApp } from 'vue'; createApp({}).mount('#app');",
            _ => "console.log('Hello World');",
        },
    )?;
    Ok(())
}

fn scaffold_cpp(name: &str, _template: &str) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(format!("{}/src", name))?;
    fs::write(
        format!("{}/CMakeLists.txt", name),
        format!(
            r#"cmake_minimum_required(VERSION 3.15) project({} CXX) set(CMAKE_CXX_STANDARD 17) add_executable({} src/main.cpp)"#,
            name, name
        ),
    )?;
    fs::write(
        format!("{}/src/main.cpp", name),
        "#include <iostream>\nint main() { std::cout << \"Hello World\" << std::endl; return 0; }",
    )?;
    Ok(())
}

fn scaffold_c(name: &str, _template: &str) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(format!("{}/src", name))?;
    fs::write(
        format!("{}/CMakeLists.txt", name),
        format!(
            r#"cmake_minimum_required(VERSION 3.15) project({} C) add_executable({} src/main.c)"#,
            name, name
        ),
    )?;
    fs::write(
        format!("{}/src/main.c", name),
        "#include <stdio.h>\nint main() { printf(\"Hello World\"); return 0; }",
    )?;
    Ok(())
}

fn scaffold_android(name: &str, template: &str) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(format!("{}/app/src/main/java/com/example/{}", name, name))?;
    fs::create_dir_all(format!("{}/app/src/main/res/layout", name))?;
    fs::create_dir_all(format!("{}/gradle/wrapper", name))?;

    let build_gradle = r#"plugins { id 'com.android.application' id 'org.jetbrains.kotlin.android' } android { namespace 'com.example.app' compileSdk 34 defaultConfig { applicationId 'com.example.app' minSdk 24 targetSdk 34 versionCode 1 versionName '1.0' } buildTypes { release { minifyEnabled false } } } dependencies { implementation 'androidx.core:core-ktx:1.12.0' implementation 'androidx.lifecycle:lifecycle-runtime-ktx:2.6.2' }"#;

    let main_kt = match template {
        "compose" => {
            r#"package com.example.app; import android.os.Bundle; import androidx.activity.ComponentActivity; import androidx.activity.compose.setContent; import androidx.compose.material3.*; class MainActivity : ComponentActivity() { override fun onCreate(savedInstanceState: Bundle?) { super.onCreate(savedInstanceState); setContent { MaterialTheme { Surface { Text(\"Hello Compose\") } } } } }"#
        }
        "mvvm" => {
            r#"package com.example.app; import android.os.Bundle; import androidx.appcompat.app.AppCompatActivity; class MainActivity : AppCompatActivity() { override fun onCreate(savedInstanceState: Bundle?) { super.onCreate(savedInstanceState); setContentView(R.layout.activity_main); } }"#
        }
        _ => {
            r#"package com.example.app; import android.os.Bundle; import androidx.appcompat.app.AppCompatActivity; class MainActivity : AppCompatActivity() { override fun onCreate(savedInstanceState: Bundle?) { super.onCreate(savedInstanceState); setContentView(R.layout.activity_main); } }"#
        }
    };

    fs::write(format!("{}/app/build.gradle", name), build_gradle)?;
    fs::write(
        format!(
            "{}/app/src/main/java/com/example/{}/MainActivity.kt",
            name, name
        ),
        main_kt,
    )?;
    fs::write(
        format!("{}/settings.gradle", name),
        "rootProject.name = 'app'",
    )?;

    let manifest = r#"<?xml version=\"1.0\" encoding=\"utf-8\"?><manifest xmlns:android=\"http://schemas.android.com/apk/res/android\"><application android:label=\"app\" android:theme=\"@android:style/Theme.Holo.Light\"></application></manifest>"#;
    fs::write(
        format!("{}/app/src/main/AndroidManifest.xml", name),
        manifest,
    )?;

    Ok(())
}
