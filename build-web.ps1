# Builds the browser bundle for Waking the Kingdom into ./dist
# Usage: powershell -ExecutionPolicy Bypass -File ./build-web.ps1 [-Dev]
param(
    [switch]$Dev
)

$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$dist = Join-Path $root "dist"
$target = Join-Path $env:TEMP "wtk-web-target"
$wasmBindgen = Join-Path $env:TEMP "opencode/wasm-bindgen-0.2.130/wasm-bindgen-0.2.130-x86_64-pc-windows-msvc/wasm-bindgen.exe"
$toolchain = "stable-x86_64-pc-windows-gnu"
$runeFonts = Join-Path $env:USERPROFILE ".cargo/git/checkouts/rune-c9b805e9ed8a3730/ab1a2a6/crates/rune/assets/web/first"

$env:PATH = "C:/msys64/mingw64/bin;$env:USERPROFILE/.cargo/bin;$env:PATH"
$env:CARGO_TARGET_DIR = $target

if (-not (Test-Path $wasmBindgen)) {
    throw "wasm-bindgen CLI not found at $wasmBindgen"
}

if ($Dev) {
    cargo "+$toolchain" build --lib --target wasm32-unknown-unknown
    $artifact = Join-Path $target "wasm32-unknown-unknown/debug/waking_the_kingdom.wasm"
    $profile = "dev"
} else {
    cargo "+$toolchain" build --lib --target wasm32-unknown-unknown --release
    $artifact = Join-Path $target "wasm32-unknown-unknown/release/waking_the_kingdom.wasm"
    $profile = "release"
}
if (-not (Test-Path $artifact)) { throw "cargo finished but $artifact is missing" }

$stage = Join-Path $dist ".next"
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Path $stage | Out-Null

$bindgenArgs = @("--target", "web", "--out-dir", $stage, "--out-name", "game")
if (-not $Dev) { $bindgenArgs += "--remove-name-section" }
& $wasmBindgen @bindgenArgs $artifact
if ($LASTEXITCODE -ne 0) { throw "wasm-bindgen failed" }

foreach ($face in @("Inter-Regular.ttf", "Inter-Medium.ttf", "Inter-SemiBold.ttf")) {
    Copy-Item (Join-Path $runeFonts $face) (Join-Path $stage $face) -Force
}

Copy-Item (Join-Path $root "index.html") (Join-Path $stage "index.html") -Force
Copy-Item (Join-Path $root "manifest.webmanifest") (Join-Path $stage "manifest.webmanifest") -Force

$assets = Join-Path $stage "assets"
if (Test-Path $assets) { Remove-Item $assets -Recurse -Force }
New-Item -ItemType Directory -Path $assets | Out-Null
Copy-Item (Join-Path $root "assets/images") (Join-Path $assets "images") -Recurse -Force
Copy-Item (Join-Path $root "assets/audio") (Join-Path $assets "audio") -Recurse -Force
Copy-Item (Join-Path $root "assets/fonts") (Join-Path $assets "fonts") -Recurse -Force

Get-ChildItem $stage | ForEach-Object {
    $dest = Join-Path $dist $_.Name
    if (Test-Path $dest) { Remove-Item $dest -Recurse -Force }
    Move-Item $_.FullName $dest
}
Remove-Item $stage -Recurse -Force

$wasmBytes = (Get-Item (Join-Path $dist "game_bg.wasm")).Length
Write-Output "Built $profile web bundle in $dist (game_bg.wasm = $wasmBytes bytes)"
Write-Output "Serve it with: python -m http.server 8080 -d $dist"
