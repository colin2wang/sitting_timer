<#
.SYNOPSIS
    Build script for Sitting Timer
.DESCRIPTION
    Builds the sitting_timer project and outputs to dist directory
#>

param(
    [ValidateSet("Release", "Debug")]
    [string]$Configuration = "Release"
)

$ErrorActionPreference = "Stop"
$ProjectRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
$DistDir = Join-Path $ProjectRoot "dist"

Write-Host "Building Sitting Timer ($Configuration)..." -ForegroundColor Cyan

# Clean dist directory
if (Test-Path $DistDir) {
    Remove-Item -Recurse -Force $DistDir
}

# Build
$cargoArgs = @("build")
if ($Configuration -eq "Release") {
    $cargoArgs += "--release"
}

Push-Location $ProjectRoot
try {
    & cargo @cargoArgs
    if ($LASTEXITCODE -ne 0) {
        throw "Cargo build failed with exit code $LASTEXITCODE"
    }
} finally {
    Pop-Location
}

# Copy output to dist
New-Item -ItemType Directory -Path $DistDir -Force | Out-Null

$targetDir = Join-Path $ProjectRoot "target\$Configuration"

$exePath = Join-Path $targetDir "sitting_timer.exe"
if (Test-Path $exePath) {
    Copy-Item $exePath -Destination $DistDir
    Write-Host "Copied: sitting_timer.exe" -ForegroundColor Green
} else {
    Write-Warning "Executable not found at $exePath"
}

# Get file size
$exeSize = (Get-Item (Join-Path $DistDir "sitting_timer.exe")).Length / 1MB
Write-Host "`nBuild complete!" -ForegroundColor Green
Write-Host "Output: $DistDir\sitting_timer.exe" -ForegroundColor Cyan
Write-Host "Size: $([math]::Round($exeSize, 2)) MB" -ForegroundColor Cyan
