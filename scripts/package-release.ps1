param(
    [string]$Version = "1.0.0"
)

$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

Write-Host "[1/4] Building React/TypeScript frontend..." -ForegroundColor Cyan
npm run build
if ($LASTEXITCODE -ne 0) {
    throw "Frontend build failed with exit code $LASTEXITCODE"
}

$HasMsvc = $null -ne (Get-Command link.exe -ErrorAction SilentlyContinue)
$TargetTriple = if ($HasMsvc) { "x86_64-pc-windows-msvc" } else { "x86_64-pc-windows-gnu" }

if ($TargetTriple -eq "x86_64-pc-windows-gnu") {
    $MingwCandidates = @()
    $WinGetWinLibs = Get-ChildItem "$env:LOCALAPPDATA\Microsoft\WinGet\Packages\BrechtSanders.WinLibs*" -Directory -ErrorAction SilentlyContinue |
        ForEach-Object { Join-Path $_.FullName "mingw64\bin" }
    if ($WinGetWinLibs) { $MingwCandidates += $WinGetWinLibs }
    $MingwCandidates += @("C:\msys64\mingw64\bin", "C:\mingw64\bin")

    $MingwBin = $MingwCandidates | Where-Object { Test-Path (Join-Path $_ "gcc.exe") } | Select-Object -First 1
    if ($MingwBin) {
        if ($MingwBin -match "\s") {
            $MingwRoot = Split-Path -Parent $MingwBin
            $CleanRoot = "C:\Users\Public\winlibs-mingw64"
            if (Test-Path $CleanRoot) {
                $item = Get-Item $CleanRoot -Force
                if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) {
                    cmd /c rmdir "$CleanRoot" | Out-Null
                }
            }
            if (-not (Test-Path (Join-Path $CleanRoot "bin\gcc.exe"))) {
                Write-Host "Mirroring MinGW toolchain to space-free path $CleanRoot..." -ForegroundColor DarkGray
                $null = robocopy "$MingwRoot" "$CleanRoot" /E /NFL /NDL /NJH /NJS /MT:8
                if ($LASTEXITCODE -ge 8) {
                    throw "robocopy failed with exit code $LASTEXITCODE"
                }
            }
            $MingwBin = Join-Path $CleanRoot "bin"
        }
        $env:PATH = "$MingwBin;$env:PATH"
        Write-Host "Using MinGW toolchain at $MingwBin" -ForegroundColor DarkGray
    }

    # Keep Cargo target directory free of spaces for MinGW dlltool/windres
    $env:CARGO_TARGET_DIR = "C:\Users\Public\khazan-cargo-target"
    $TargetReleaseDir = Join-Path $env:CARGO_TARGET_DIR "$TargetTriple\release"

    Write-Host "[2/4] Building Tauri Rust binary (+stable-x86_64-pc-windows-gnu)..." -ForegroundColor Cyan
    cargo +stable-x86_64-pc-windows-gnu build --manifest-path "src-tauri\Cargo.toml" --release --target $TargetTriple
} else {
    $TargetReleaseDir = Join-Path $Root "src-tauri\target\$TargetTriple\release"
    Write-Host "[2/4] Building Tauri Rust binary ($TargetTriple)..." -ForegroundColor Cyan
    cargo build --manifest-path "src-tauri\Cargo.toml" --release --target $TargetTriple
}
if ($LASTEXITCODE -ne 0) {
    throw "Cargo build failed with exit code $LASTEXITCODE"
}
$ExeCandidates = @(
    (Join-Path $TargetReleaseDir "khazan-for-eazy-mode.exe"),
    (Join-Path $TargetReleaseDir "KhazanForEazyMode.exe")
)
$BuiltExe = $ExeCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $BuiltExe) {
    throw "Compiled executable not found in $TargetReleaseDir"
}

Write-Host "[3/4] Preparing dist-release staging directory..." -ForegroundColor Cyan
$DistRelease = Join-Path $Root "dist-release"
$StagingDir = Join-Path $DistRelease "KhazanForEazyMode-v$Version-win64"
if (Test-Path $DistRelease) {
    Remove-Item -Recurse -Force $DistRelease
}
New-Item -ItemType Directory -Force -Path $StagingDir | Out-Null

Copy-Item -Force $BuiltExe (Join-Path $StagingDir "KhazanForEazyMode.exe")
Copy-Item -Force (Join-Path $Root "README.md") (Join-Path $StagingDir "README.md")
Copy-Item -Force (Join-Path $Root "LICENSE") (Join-Path $StagingDir "LICENSE")

# Include WebView2Loader.dll beside the executable when available
$WebViewDll = Get-ChildItem -Path $TargetReleaseDir -Filter "WebView2Loader.dll" -Recurse -ErrorAction SilentlyContinue |
    Select-Object -First 1
if (-not $WebViewDll) {
    $CargoReg = Join-Path $env:USERPROFILE ".cargo\registry"
    if (Test-Path $CargoReg) {
        $WebViewDll = Get-ChildItem -Path $CargoReg -Filter "WebView2Loader.dll" -Recurse -ErrorAction SilentlyContinue |
            Where-Object { $_.FullName -match "x64" } |
            Select-Object -First 1
    }
}
if ($WebViewDll) {
    Copy-Item -Force $WebViewDll.FullName (Join-Path $StagingDir "WebView2Loader.dll")
    Write-Host "Included WebView2Loader.dll from $($WebViewDll.FullName)" -ForegroundColor DarkGray
}

Write-Host "[4/4] Creating release archive..." -ForegroundColor Cyan
$ZipPath = Join-Path $DistRelease "KhazanForEazyMode-v$Version-win64.zip"
Compress-Archive -Path "$StagingDir\*" -DestinationPath $ZipPath -Force

Write-Host "Release package ready: $ZipPath" -ForegroundColor Green
