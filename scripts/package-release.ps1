param(
    [string]$Version = "1.0.0"
)

$ErrorActionPreference = "Continue"

$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

$HasMsvc = $null -ne (Get-Command link.exe -ErrorAction SilentlyContinue)
$TargetTriple = if ($HasMsvc) { "x86_64-pc-windows-msvc" } else { "x86_64-pc-windows-gnu" }

if ($TargetTriple -eq "x86_64-pc-windows-gnu") {
    $MingwCandidates = @("C:\Users\Public\winlibs-mingw64\bin", "C:\msys64\mingw64\bin", "C:\mingw64\bin")
    $WinGetWinLibs = Get-ChildItem "$env:LOCALAPPDATA\Microsoft\WinGet\Packages\BrechtSanders.WinLibs*" -Directory -ErrorAction SilentlyContinue |
        ForEach-Object { Join-Path $_.FullName "mingw64\bin" }
    if ($WinGetWinLibs) { $MingwCandidates += $WinGetWinLibs }

    $MingwBin = $MingwCandidates | Where-Object { Test-Path (Join-Path $_ "gcc.exe") } | Select-Object -First 1
    if ($MingwBin -and ($MingwBin -match "\s")) {
        $MingwRoot = Split-Path -Parent $MingwBin
        $CleanRoot = "C:\Users\Public\winlibs-mingw64"
        if (-not (Test-Path (Join-Path $CleanRoot "bin\gcc.exe"))) {
            $null = robocopy "$MingwRoot" "$CleanRoot" /E /NFL /NDL /NJH /NJS /MT:8
        }
        $MingwBin = Join-Path $CleanRoot "bin"
    }
    if ($MingwBin) {
        $env:PATH = "$MingwBin;$env:PATH"
        Write-Host "Using MinGW toolchain at $MingwBin" -ForegroundColor DarkGray
    }

    $env:CARGO_TARGET_DIR = "C:\Users\Public\khazan-cargo-target-native"
    $TargetReleaseDir = Join-Path $env:CARGO_TARGET_DIR "$TargetTriple\release"

    Write-Host "[1/3] Building native Rust binary (+stable-x86_64-pc-windows-gnu)..." -ForegroundColor Cyan
    & cargo +stable-x86_64-pc-windows-gnu build --release --target $TargetTriple
} else {
    $TargetReleaseDir = Join-Path $Root "target\$TargetTriple\release"
    Write-Host "[1/3] Building native Rust binary ($TargetTriple)..." -ForegroundColor Cyan
    & cargo build --release --target $TargetTriple
}

if ($LASTEXITCODE -ne 0) {
    Write-Error "Cargo build failed with exit code $LASTEXITCODE"
    exit $LASTEXITCODE
}

$BuiltExe = Join-Path $TargetReleaseDir "KhazanForEazyMode.exe"
if (-not (Test-Path $BuiltExe)) {
    Write-Error "Compiled executable not found at $BuiltExe"
    exit 1
}

Write-Host "[2/3] Staging dist-release folder..." -ForegroundColor Cyan
$DistRelease = Join-Path $Root "dist-release"
$StagingDir = Join-Path $DistRelease "KhazanForEazyMode-v$Version-win64"
if (Test-Path $DistRelease) {
    Remove-Item -Recurse -Force $DistRelease
}
New-Item -ItemType Directory -Force -Path $StagingDir | Out-Null

Copy-Item -Force $BuiltExe (Join-Path $StagingDir "KhazanForEazyMode.exe")
Copy-Item -Force (Join-Path $Root "README.md") (Join-Path $StagingDir "README.md")
Copy-Item -Force (Join-Path $Root "LICENSE") (Join-Path $StagingDir "LICENSE")

Write-Host "[3/3] Creating release ZIP archive..." -ForegroundColor Cyan
$ZipPath = Join-Path $DistRelease "KhazanForEazyMode-v$Version-win64.zip"
Compress-Archive -Path "$StagingDir\*" -DestinationPath $ZipPath -Force

if (-not (Test-Path $ZipPath)) {
    Write-Error "Failed to create release archive at $ZipPath"
    exit 1
}

Write-Host "Native release package ready: $ZipPath" -ForegroundColor Green
exit 0
