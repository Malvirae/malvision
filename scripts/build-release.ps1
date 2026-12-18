$ErrorActionPreference = "Stop"

$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$DesktopDir = Join-Path $Root "apps\desktop"
$ReleaseDir = Join-Path $Root "dist-release"
$TargetExe = Join-Path $Root "target\release\malvision-desktop.exe"
$Version = "2.0.0"

Write-Host "=== Malvision $Version — Release Build & Packaging ===" -ForegroundColor Cyan

Get-Process -Name "malvision-desktop" -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 300

Push-Location $DesktopDir
try {
    Write-Host "[1/6] TypeScript & Vite build..." -ForegroundColor Yellow
    npx tsc --noEmit
    if ($LASTEXITCODE -ne 0) { throw "tsc --noEmit failed ($LASTEXITCODE)" }
    npm run build
    if ($LASTEXITCODE -ne 0) { throw "npm run build failed ($LASTEXITCODE)" }
} finally {
    Pop-Location
}

Push-Location $Root
try {
    Write-Host "[2/6] cargo fmt --check..." -ForegroundColor Yellow
    cargo fmt --all --check
    if ($LASTEXITCODE -ne 0) { throw "cargo fmt failed ($LASTEXITCODE)" }

    Write-Host "[3/6] cargo clippy --workspace..." -ForegroundColor Yellow
    cargo clippy --workspace --all-targets -- -D warnings
    if ($LASTEXITCODE -ne 0) { throw "cargo clippy failed ($LASTEXITCODE)" }

    Write-Host "[4/6] cargo test --workspace..." -ForegroundColor Yellow
    cargo test --workspace
    if ($LASTEXITCODE -ne 0) { throw "cargo test failed ($LASTEXITCODE)" }

    Write-Host "[5/6] cargo build --release -p malvision-desktop..." -ForegroundColor Yellow
    cargo build --release -p malvision-desktop
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed ($LASTEXITCODE)" }
} finally {
    Pop-Location
}

if (-not (Test-Path $TargetExe)) {
    throw "Missing release binary: $TargetExe"
}

$JsBundle = Get-ChildItem (Join-Path $DesktopDir "dist\assets\index-*.js") | Select-Object -First 1
if (-not $JsBundle) {
    throw "Missing dist/assets/index-*.js bundle"
}
$ExeBytes = [System.IO.File]::ReadAllBytes($TargetExe)
$ExeAscii = [System.Text.Encoding]::ASCII.GetString($ExeBytes)
if (-not $ExeAscii.Contains($JsBundle.Name)) {
    throw "Embedded bundle check failed: $($JsBundle.Name) not found in $TargetExe"
}
Write-Host "[OK] Embedded bundle verified: $($JsBundle.Name)" -ForegroundColor Green

Write-Host "[6/6] Generating dist-release artifacts..." -ForegroundColor Yellow
if (Test-Path $ReleaseDir) {
    Remove-Item -Path $ReleaseDir -Recurse -Force
}
New-Item -ItemType Directory -Path $ReleaseDir | Out-Null

$StandaloneOut = Join-Path $ReleaseDir "Malvision-$Version-win-x64.exe"
Copy-Item -Path $TargetExe -Destination $StandaloneOut -Force

$PortableStage = Join-Path $ReleaseDir "_portable_stage"
New-Item -ItemType Directory -Path $PortableStage | Out-Null
Copy-Item -Path $TargetExe -Destination (Join-Path $PortableStage "Malvision.exe") -Force
Set-Content -Path (Join-Path $PortableStage "portable.flag") -Value "portable=1" -Encoding ASCII
$ReadmePortable = @"
Malvision $Version — Edition Portable (Windows x64)
===================================================

1. Lancez Malvision.exe directement depuis ce dossier ou une cle USB.
2. La presence de 'portable.flag' active automatiquement le Mode Portable :
   toutes vos donnees locales (coffres, known_hosts.json, ui_settings.json,
   profils Web) sont stockees dans le sous-dossier 'data\' a cote de Malvision.exe.
3. Aucune donnee n'est ecrite dans %LOCALAPPDATA%\MalvisionV2\.
"@
Set-Content -Path (Join-Path $PortableStage "LISEZMOI.txt") -Value $ReadmePortable -Encoding UTF8

$PortableZip = Join-Path $ReleaseDir "Malvision-$Version-win-x64-portable.zip"
Compress-Archive -Path (Join-Path $PortableStage "*") -DestinationPath $PortableZip -Force
Remove-Item -Path $PortableStage -Recurse -Force

$HasNsis = [bool](Get-Command makensis -ErrorAction SilentlyContinue)
$HasWix = [bool](Get-Command candle -ErrorAction SilentlyContinue) -or [bool](Get-Command wix -ErrorAction SilentlyContinue)
if ($HasNsis -or $HasWix) {
    Write-Host "[INFO] Installer toolchain detected, attempting Tauri bundle..." -ForegroundColor Cyan
    Push-Location $DesktopDir
    try {
        npx tauri build
        if ($LASTEXITCODE -eq 0) {
            Get-ChildItem (Join-Path $Root "target\release\bundle") -Recurse -Include *.exe,*.msi -ErrorAction SilentlyContinue | ForEach-Object {
                Copy-Item -Path $_.FullName -Destination $ReleaseDir -Force
            }
        } else {
            Write-Host "[INFO] Tauri NSIS/MSI bundle returned exit code $LASTEXITCODE; continuing with standalone & portable artifacts." -ForegroundColor Yellow
        }
    } finally {
        Pop-Location
    }
} else {
    Write-Host "[INFO] makensis/WiX not detected on this host — skipping NSIS/MSI installer (standalone .exe & portable .zip generated)." -ForegroundColor Gray
}

$ShaFile = Join-Path $ReleaseDir "SHA256SUMS.txt"
$ShaLines = @()
Get-ChildItem -Path $ReleaseDir -File | Sort-Object Name | ForEach-Object {
    if ($_.Name -ne "SHA256SUMS.txt") {
        $h = (Get-FileHash -Path $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
        $ShaLines += "$h  $($_.Name)"
    }
}
Set-Content -Path $ShaFile -Value $ShaLines -Encoding ASCII

Write-Host "=== Release $Version ready in $ReleaseDir ===" -ForegroundColor Green
Get-ChildItem -Path $ReleaseDir -File | Format-Table Name, Length
