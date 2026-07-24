$ErrorActionPreference = 'Stop'
$pm = Resolve-Path (Join-Path $PSScriptRoot 'target\release\project_manager.exe')
$work = $PSScriptRoot

function Test-Template {
    param(
        [string]$Name,
        [string]$Type,
        [string]$Template,
        [scriptblock]$Build
    )
    Write-Host "==== Testing $Name ($Type/$Template) ====" -ForegroundColor Cyan
    & $pm create $Name --type $Type $Template | Out-Null
    # Write local.properties so gradle can find the Android SDK
    $sdk = $env:ANDROID_HOME
    if (-not $sdk) { $sdk = $env:ANDROID_SDK_ROOT }
    if (-not $sdk) {
        $candidates = @(
            "C:\Android\sdk",
            "$env:USERPROFILE\Desktop\android\sdk",
            "$env:LOCALAPPDATA\Android\Sdk",
            "$env:ANDROID_HOME",
            "$env:ANDROID_SDK_ROOT"
        )
        foreach ($c in $candidates) {
            if ($c -and (Test-Path $c)) { $sdk = $c; break }
        }
    }
    if (-not (Test-Path $Name)) {
        Write-Host "CREATE FAILED" -ForegroundColor Red
        return $false
    }
    if ($sdk) {
        $content = "sdk.dir=$($sdk.Replace('\','/'))`n"
        Set-Content -Path (Join-Path $Name 'local.properties') -Value $content -Encoding ascii
    }
    Push-Location $Name
    try {
        & $Build
        Write-Host "PASS" -ForegroundColor Green
        return $true
    } catch {
        Write-Host "FAIL: $_" -ForegroundColor Red
        return $false
    } finally {
        Pop-Location
        if (Test-Path $Name) { Remove-Item -Recurse -Force $Name }
    }
}

$results = @()

$results += Test-Template -Name 'JsBasic' -Type 'js' -Template 'basic' -Build {
    pnpm install
    pnpm run build
}

$results += Test-Template -Name 'JsNode' -Type 'js' -Template 'node' -Build {
    pnpm install
    pnpm run build
}

$results += Test-Template -Name 'JsExpress' -Type 'js' -Template 'express' -Build {
    pnpm install
    pnpm run build
}

$results += Test-Template -Name 'JsVite' -Type 'js' -Template 'vite' -Build {
    pnpm install
    pnpm run build
}

$results += Test-Template -Name 'TsBasic' -Type 'ts' -Template 'basic' -Build {
    pnpm install
    pnpm run build
}

$results += Test-Template -Name 'TsNode' -Type 'ts' -Template 'node' -Build {
    pnpm install
    pnpm run build
}

$results += Test-Template -Name 'TsReact' -Type 'ts' -Template 'react' -Build {
    pnpm install
    pnpm run build
}

$results += Test-Template -Name 'TsVite' -Type 'ts' -Template 'vite' -Build {
    pnpm install
    pnpm run build
}

$results += Test-Template -Name 'CppBasic' -Type 'cpp' -Template 'basic' -Build {
    mkdir build | Out-Null
    Set-Location build
    cmake ..
    cmake --build .
}

$results += Test-Template -Name 'CppLib' -Type 'cpp' -Template 'lib' -Build {
    mkdir build | Out-Null
    Set-Location build
    cmake ..
    cmake --build .
}

$results += Test-Template -Name 'CppExec' -Type 'cpp' -Template 'exec' -Build {
    mkdir build | Out-Null
    Set-Location build
    cmake ..
    cmake --build .
}

$results += Test-Template -Name 'CBasic' -Type 'c' -Template 'basic' -Build {
    mkdir build | Out-Null
    Set-Location build
    cmake ..
    cmake --build .
}

$results += Test-Template -Name 'CLib' -Type 'c' -Template 'lib' -Build {
    mkdir build | Out-Null
    Set-Location build
    cmake ..
    cmake --build .
}

$results += Test-Template -Name 'CExec' -Type 'c' -Template 'exec' -Build {
    mkdir build | Out-Null
    Set-Location build
    cmake ..
    cmake --build .
}

$results += Test-Template -Name 'AndroidBasic' -Type 'android' -Template 'basic' -Build {
    gradle :app:assembleDebug
}

$results += Test-Template -Name 'AndroidCompose' -Type 'android' -Template 'compose' -Build {
    gradle :app:assembleDebug
}

$results += Test-Template -Name 'AndroidMvvm' -Type 'android' -Template 'mvvm' -Build {
    gradle :app:assembleDebug
}

Write-Host "`n==== SUMMARY ====" -ForegroundColor Yellow
$passed = ($results | Where-Object { $_ -eq $true }).Count
$total = $results.Count
Write-Host "$passed / $total passed"
