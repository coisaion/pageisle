$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
$targetExe = Join-Path $root "src-tauri\target\release\pageisle.exe"
$portableDir = Join-Path $root "dist-portable\PageIsle"
$portableExe = Join-Path $portableDir "PageIsle.exe"
$dataDir = Join-Path $portableDir "data"

Push-Location $root
try {
    & "$root\scripts\build-installer.cmd"
    if ($LASTEXITCODE -ne 0) {
        throw "Tauri build failed with exit code $LASTEXITCODE"
    }
    if (-not (Test-Path $targetExe)) {
        throw "Tauri release executable was not produced: $targetExe"
    }

    if (Test-Path $portableDir) {
        Remove-Item -LiteralPath $portableDir -Recurse -Force
    }
    New-Item -ItemType Directory -Force $dataDir | Out-Null
    Copy-Item -LiteralPath $targetExe -Destination $portableExe
    Set-Content -LiteralPath (Join-Path $portableDir "portable.flag") -Value "PageIsle Portable" -Encoding Ascii
    Set-Content -LiteralPath (Join-Path $portableDir "README.txt") -Value "PageIsle portable. Keep PageIsle.exe, portable.flag and data together." -Encoding UTF8

    Write-Host "Portable build: $portableDir"
}
finally {
    Pop-Location
}
