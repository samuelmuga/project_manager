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
    fs::create_dir_all(format!("{}/src", name))?;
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
            "cmake_minimum_required(VERSION 3.15)\nproject({} CXX)\nset(CMAKE_CXX_STANDARD 17)\nadd_executable({} src/main.cpp)\n",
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
            "cmake_minimum_required(VERSION 3.15)\nproject({} C)\nadd_executable({} src/main.c)\n",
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
    let pkg_dir = format!("{}/app/src/main/java/com/example/{}", name, name);
    fs::create_dir_all(pkg_dir.clone())?;
    fs::create_dir_all(format!("{}/app/src/main/res/layout", name))?;
    fs::create_dir_all(format!("{}/app/src/main/res/values", name))?;
    fs::create_dir_all(format!("{}/gradle/wrapper", name))?;
    fs::create_dir_all(format!("{}/ui", pkg_dir))?;
    fs::create_dir_all(format!("{}/data/repository", pkg_dir))?;
    fs::create_dir_all(format!("{}/data/model", pkg_dir))?;

    let settings_gradle = format!("rootProject.name = '{}'\ninclude ':app'\n", name);
    fs::write(format!("{}/settings.gradle", name), settings_gradle)?;

    let gradle_properties = "android.useAndroidX=true\nandroid.enableJetifier=true\n";
    fs::write(format!("{}/gradle.properties", name), gradle_properties)?;

    let root_build_gradle = r#"buildscript {
    repositories {
        google()
        mavenCentral()
    }
    dependencies {
        classpath 'com.android.tools.build:gradle:8.3.0'
        classpath 'org.jetbrains.kotlin:kotlin-gradle-plugin:1.9.22'
    }
}

allprojects {
    repositories {
        google()
        mavenCentral()
    }
}
"#;
    fs::write(format!("{}/build.gradle", name), root_build_gradle)?;

    let app_build_gradle = if template == "compose" {
        r#"apply plugin: 'com.android.application'
apply plugin: 'org.jetbrains.kotlin.android'

android {
    namespace 'com.example.app'
    compileSdk 34

    defaultConfig {
        applicationId 'com.example.app'
        minSdk 24
        targetSdk 34
        versionCode 1
        versionName "1.0"
    }

    buildTypes {
        release {
            minifyEnabled false
            proguardFiles getDefaultProguardFile('proguard-android-optimize.txt'), 'proguard-rules.pro'
        }
    }

    buildFeatures {
        compose true
    }

    composeOptions {
        kotlinCompilerExtensionVersion '1.6.10'
    }

    compileOptions {
        sourceCompatibility JavaVersion.VERSION_1_8
        targetCompatibility JavaVersion.VERSION_1_8
    }

    kotlinOptions {
        jvmTarget = '1.8'
    }
}

dependencies {
    implementation 'androidx.appcompat:appcompat:1.6.1'
    implementation 'androidx.core:core-ktx:1.12.0'
    implementation 'androidx.lifecycle:lifecycle-runtime-ktx:2.6.2'
    implementation 'androidx.lifecycle:lifecycle-viewmodel-ktx:2.6.2'
    implementation 'androidx.lifecycle:lifecycle-livedata-ktx:2.6.2'
    implementation 'androidx.recyclerview:recyclerview:1.3.2'
    implementation 'androidx.compose.ui:ui:1.6.4'
    implementation 'androidx.compose.ui:ui-graphics:1.6.4'
    implementation 'androidx.compose.ui:ui-tooling-preview:1.6.4'
    implementation 'androidx.compose.material3:material3:1.2.0'
}
"#
    } else {
        r#"apply plugin: 'com.android.application'
apply plugin: 'org.jetbrains.kotlin.android'

android {
    namespace 'com.example.app'
    compileSdk 34

    defaultConfig {
        applicationId 'com.example.app'
        minSdk 24
        targetSdk 34
        versionCode 1
        versionName "1.0"
    }

    buildTypes {
        release {
            minifyEnabled false
            proguardFiles getDefaultProguardFile('proguard-android-optimize.txt'), 'proguard-rules.pro'
        }
    }

    buildFeatures {
        viewBinding true
    }

    compileOptions {
        sourceCompatibility JavaVersion.VERSION_1_8
        targetCompatibility JavaVersion.VERSION_1_8
    }

    kotlinOptions {
        jvmTarget = '1.8'
    }
}

dependencies {
    implementation 'androidx.appcompat:appcompat:1.6.1'
    implementation 'androidx.activity:activity-ktx:1.8.0'
    implementation 'androidx.core:core-ktx:1.12.0'
    implementation 'androidx.lifecycle:lifecycle-runtime-ktx:2.6.2'
    implementation 'androidx.lifecycle:lifecycle-viewmodel-ktx:2.6.2'
    implementation 'androidx.lifecycle:lifecycle-livedata-ktx:2.6.2'
    implementation 'androidx.recyclerview:recyclerview:1.3.2'
}
"#
    };
    fs::write(format!("{}/app/build.gradle", name), app_build_gradle)?;

    let manifest = r#"<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android">
    <application
        android:label="app"
        android:theme="@style/Theme.AppCompat.Light">
        <activity
            android:name=".MainActivity"
            android:exported="true">
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
        </activity>
    </application>
</manifest>"#;
    fs::write(
        format!("{}/app/src/main/AndroidManifest.xml", name),
        manifest,
    )?;

    let strings = r#"<?xml version="1.0" encoding="utf-8"?>
<resources>
    <string name="app_name">app</string>
    <string name="title">MVVM Demo</string>
    <string name="hint">Enter text</string>
    <string name="save">Save</string>
</resources>"#;
    fs::write(
        format!("{}/app/src/main/res/values/strings.xml", name),
        strings,
    )?;

    let themes = r#"<?xml version="1.0" encoding="utf-8"?>
<resources>
    <style name="Theme.AppCompat.Light" parent="Theme.AppCompat.Light.DarkActionBar" />
</resources>"#;
    fs::write(
        format!("{}/app/src/main/res/values/themes.xml", name),
        themes,
    )?;

    let activity_main = r#"<?xml version="1.0" encoding="utf-8"?>
<LinearLayout xmlns:android="http://schemas.android.com/apk/res/android"
    android:layout_width="match_parent"
    android:layout_height="match_parent"
    android:orientation="vertical"
    android:padding="16dp">

    <EditText
        android:id="@+id/editText"
        android:layout_width="match_parent"
        android:layout_height="wrap_content"
        android:hint="@string/hint" />

    <Button
        android:id="@+id/buttonSave"
        android:layout_width="wrap_content"
        android:layout_height="wrap_content"
        android:text="@string/save"
        android:layout_marginTop="8dp" />

    <TextView
        android:id="@+id/textView"
        android:layout_width="match_parent"
        android:layout_height="wrap_content"
        android:layout_marginTop="16dp"
        android:textSize="18sp" />

</LinearLayout>"#;
    fs::write(
        format!("{}/app/src/main/res/layout/activity_main.xml", name),
        activity_main,
    )?;

    if template == "compose" {
        let main_kt = r#"package com.example.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            MaterialTheme {
                Surface {
                    Text("Hello Compose")
                }
            }
        }
    }
}"#;
        fs::write(
            format!("{}/app/src/main/java/com/example/{}/MainActivity.kt", name, name),
            main_kt,
        )?;
    } else if template == "mvvm" {
        let main_activity = r#"package com.example.app

import android.os.Bundle
import androidx.activity.viewModels
import androidx.appcompat.app.AppCompatActivity
import com.example.app.databinding.ActivityMainBinding

class MainActivity : AppCompatActivity() {
    private lateinit var binding: ActivityMainBinding
    private val viewModel: MainViewModel by viewModels()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        binding = ActivityMainBinding.inflate(layoutInflater)
        setContentView(binding.root)

        binding.buttonSave.setOnClickListener {
            val text = binding.editText.text.toString()
            viewModel.saveText(text)
        }

        viewModel.savedText.observe(this) { text ->
            binding.textView.text = text ?: "No saved text"
        }
    }
}"#;
        fs::write(
            format!("{}/app/src/main/java/com/example/{}/MainActivity.kt", name, name),
            main_activity,
        )?;

        let main_view_model = r#"package com.example.app.ui

import androidx.lifecycle.LiveData
import androidx.lifecycle.MutableLiveData
import androidx.lifecycle.ViewModel

class MainViewModel : ViewModel() {
    private val _savedText = MutableLiveData<String?>()
    val savedText: LiveData<String?> = _savedText

    fun saveText(text: String) {
        _savedText.value = text
    }
}"#;
        fs::write(
            format!("{}/app/src/main/java/com/example/{}/ui/MainViewModel.kt", name, name),
            main_view_model,
        )?;

        let main_repository = r#"package com.example.app.data.repository

class MainRepository {
    fun saveText(text: String): String {
        return text
    }
}"#;
        fs::write(
            format!("{}/app/src/main/java/com/example/{}/data/repository/MainRepository.kt", name, name),
            main_repository,
        )?;

        let item_model = r#"package com.example.app.data.model

data class Item(val id: Int, val text: String)
"#;
        fs::write(
            format!("{}/app/src/main/java/com/example/{}/data/model/Item.kt", name, name),
            item_model,
        )?;
    } else {
        let main_kt = r#"package com.example.app

import android.os.Bundle
import androidx.appcompat.app.AppCompatActivity

class MainActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)
    }
}"#;
        fs::write(
            format!("{}/app/src/main/java/com/example/{}/MainActivity.kt", name, name),
            main_kt,
        )?;
    }

    Ok(())
}
