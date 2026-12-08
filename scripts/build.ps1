param(
    [switch]$SkipTests
)

$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot -Parent
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    if (Test-Path "D:\app\cargo\bin") {
        $env:RUSTUP_HOME = "D:\app\rustup"
        $env:CARGO_HOME = "D:\app\cargo"
        $env:PATH = "D:\app\cargo\bin;D:\app\w64devkit\w64devkit\bin;" + $env:PATH
    }
}
$env:DOTNET_CLI_TELEMETRY_OPTOUT = "1"
$env:DOTNET_NOLOGO = "1"

if (-not $SkipTests) {
    Push-Location (Join-Path $root "engine")
    try { cargo test } finally { Pop-Location }
}

Push-Location (Join-Path $root "engine")
try { cargo build --release } finally { Pop-Location }

$out = Join-Path $root "artifacts\oread"
$dotnet = "dotnet"
if (Test-Path "D:\app\dotnet\dotnet.exe") {
    $dotnet = "D:\app\dotnet\dotnet.exe"
} elseif (-not (Get-Command dotnet -ErrorAction SilentlyContinue)) {
    throw ".NET 8 SDK not found. Install it or add dotnet to PATH."
}
& $dotnet publish (Join-Path $root "app\Oread\Oread.csproj") -c Release -p:Platform=x64 -r win-x64 --self-contained true -o $out
if ($LASTEXITCODE -ne 0) { throw "dotnet publish failed" }

# WinUI publish can omit generated XAML resources when a custom -o is used.
$buildDir = Join-Path $root "app\Oread\bin\x64\Release\net8.0-windows10.0.19041.0\win-x64"
Copy-Item (Join-Path $buildDir "*") $out -Recurse -Force

Copy-Item (Join-Path $root "engine\target\release\oread_core.dll") $out -Force
Copy-Item (Join-Path $root "engine\vendor\pdfium\bin\pdfium.dll") $out -Force
Copy-Item (Join-Path $root "engine\vendor\pdfium\LICENSE") (Join-Path $out "PDFIUM-LICENSE.txt") -Force
Write-Host "Built: $out\Oread.exe"
