$ErrorActionPreference = "Stop"

$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$DesktopDir = Join-Path $Root "apps\desktop"
$ReleaseDir = Join-Path $Root "dist-release"
$TargetReleaseDir = Join-Path $Root "target\release"
$TargetExe = Join-Path $TargetReleaseDir "malvision-desktop.exe"
$TargetWebView2Dll = Join-Path $TargetReleaseDir "WebView2Loader.dll"
$Version = "2.0.0"

Write-Host "=== Malvision $Version — Release Build & Packaging ===" -ForegroundColor Cyan

Get-Process -Name "malvision-desktop", "Malvision" -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 300

Push-Location $DesktopDir
try {
    Write-Host "[1/7] TypeScript & Vite build..." -ForegroundColor Yellow
    npx tsc --noEmit
    if ($LASTEXITCODE -ne 0) { throw "tsc --noEmit failed ($LASTEXITCODE)" }
    npm run build
    if ($LASTEXITCODE -ne 0) { throw "npm run build failed ($LASTEXITCODE)" }
} finally {
    Pop-Location
}

Push-Location $Root
try {
    Write-Host "[2/7] cargo fmt --check..." -ForegroundColor Yellow
    cargo fmt --all --check
    if ($LASTEXITCODE -ne 0) { throw "cargo fmt failed ($LASTEXITCODE)" }

    Write-Host "[3/7] cargo clippy --workspace..." -ForegroundColor Yellow
    cargo clippy --workspace --all-targets -- -D warnings
    if ($LASTEXITCODE -ne 0) { throw "cargo clippy failed ($LASTEXITCODE)" }

    Write-Host "[4/7] cargo test --workspace..." -ForegroundColor Yellow
    cargo test --workspace
    if ($LASTEXITCODE -ne 0) { throw "cargo test failed ($LASTEXITCODE)" }

    Write-Host "[5/7] cargo build --release -p malvision-desktop..." -ForegroundColor Yellow
    cargo build --release -p malvision-desktop
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed ($LASTEXITCODE)" }
} finally {
    Pop-Location
}

if (-not (Test-Path -LiteralPath $TargetExe)) {
    throw "Missing release binary: $TargetExe"
}
if (-not (Test-Path -LiteralPath $TargetWebView2Dll)) {
    throw "Missing required WebView2Loader.dll: $TargetWebView2Dll"
}

$SiblingDlls = Get-ChildItem -Path $TargetReleaseDir -Filter "*.dll" -File | Sort-Object Name
Write-Host "[OK] Bundled DLLs detected: $(($SiblingDlls | Select-Object -ExpandProperty Name) -join ', ')" -ForegroundColor Green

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

Write-Host "[6/7] Generating dist-release artifacts..." -ForegroundColor Yellow
if (Test-Path -LiteralPath $ReleaseDir) {
    Remove-Item -LiteralPath $ReleaseDir -Recurse -Force
}
New-Item -ItemType Directory -Path $ReleaseDir | Out-Null

# Standalone archive (mode standard %LOCALAPPDATA%\MalvisionV2\, sans portable.flag)
$StandaloneStage = Join-Path $ReleaseDir "_standalone_stage"
New-Item -ItemType Directory -Path $StandaloneStage | Out-Null
Copy-Item -LiteralPath $TargetExe -Destination (Join-Path $StandaloneStage "Malvision.exe") -Force
foreach ($dll in $SiblingDlls) {
    Copy-Item -LiteralPath $dll.FullName -Destination (Join-Path $StandaloneStage $dll.Name) -Force
}
$ReadmeStandalone = @"
Malvision $Version — Edition Standalone (Windows x64)
=====================================================

1. Extrayez l'integralite de cette archive dans un dossier de votre choix.
2. Conservez imperativement WebView2Loader.dll dans le meme dossier que Malvision.exe.
3. Lancez Malvision.exe : vos donnees locales (coffres, known_hosts.json,
   ui_settings.json, profils Web) sont stockees dans %LOCALAPPDATA%\MalvisionV2\.
"@
Set-Content -Path (Join-Path $StandaloneStage "LISEZMOI.txt") -Value $ReadmeStandalone -Encoding UTF8

$StandaloneZip = Join-Path $ReleaseDir "Malvision-$Version-win-x64-standalone.zip"
Compress-Archive -Path (Join-Path $StandaloneStage "*") -DestinationPath $StandaloneZip -Force
Remove-Item -LiteralPath $StandaloneStage -Recurse -Force

# Portable archive (mode portable <exe_dir>\data\, avec portable.flag)
$PortableStage = Join-Path $ReleaseDir "_portable_stage"
New-Item -ItemType Directory -Path $PortableStage | Out-Null
Copy-Item -LiteralPath $TargetExe -Destination (Join-Path $PortableStage "Malvision.exe") -Force
foreach ($dll in $SiblingDlls) {
    Copy-Item -LiteralPath $dll.FullName -Destination (Join-Path $PortableStage $dll.Name) -Force
}
Set-Content -Path (Join-Path $PortableStage "portable.flag") -Value "portable=1" -Encoding ASCII
$ReadmePortable = @"
Malvision $Version — Edition Portable (Windows x64)
===================================================

1. Extrayez l'integralite de cette archive dans un dossier ou sur une cle USB.
2. Conservez imperativement WebView2Loader.dll dans le meme dossier que Malvision.exe.
3. La presence de 'portable.flag' active automatiquement le Mode Portable :
   toutes vos donnees locales (coffres, known_hosts.json, ui_settings.json,
   profils Web) sont stockees dans le sous-dossier 'data\' a cote de Malvision.exe.
4. Aucune donnee n'est ecrite dans %LOCALAPPDATA%\MalvisionV2\.
"@
Set-Content -Path (Join-Path $PortableStage "LISEZMOI.txt") -Value $ReadmePortable -Encoding UTF8

$PortableZip = Join-Path $ReleaseDir "Malvision-$Version-win-x64-portable.zip"
Compress-Archive -Path (Join-Path $PortableStage "*") -DestinationPath $PortableZip -Force
Remove-Item -LiteralPath $PortableStage -Recurse -Force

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
            Write-Host "[INFO] Tauri NSIS/MSI bundle returned exit code $LASTEXITCODE; continuing with standalone.zip & portable.zip artifacts." -ForegroundColor Yellow
        }
    } finally {
        Pop-Location
    }
} else {
    Write-Host "[INFO] makensis/WiX not detected on this host — skipping NSIS/MSI installer (standalone.zip & portable.zip generated)." -ForegroundColor Gray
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

Write-Host "[7/7] Portable smoke test in isolated temp directory..." -ForegroundColor Yellow
$SmokeDir = Join-Path $env:TEMP "malvision-portable-smoke"
if (Test-Path -LiteralPath $SmokeDir) {
    Remove-Item -LiteralPath $SmokeDir -Recurse -Force
}
$smokeProc = $null
try {
    Expand-Archive -LiteralPath $PortableZip -DestinationPath $SmokeDir -Force
    foreach ($reqFile in @("Malvision.exe", "WebView2Loader.dll", "portable.flag", "LISEZMOI.txt")) {
        $p = Join-Path $SmokeDir $reqFile
        if (-not (Test-Path -LiteralPath $p)) {
            throw "Portable smoke test failed: missing $reqFile in extracted archive"
        }
    }

    $smokeExe = Join-Path $SmokeDir "Malvision.exe"
    $smokeProc = Start-Process -FilePath $smokeExe -WorkingDirectory $SmokeDir -PassThru
    $null = $smokeProc.WaitForInputIdle(5000)
    Start-Sleep -Seconds 3
    $smokeProc.Refresh()

    if ($smokeProc.HasExited) {
        throw "Portable smoke test failed: Malvision.exe exited prematurely (exit code $($smokeProc.ExitCode))"
    }
    if (-not $smokeProc.Responding) {
        throw "Portable smoke test failed: Malvision.exe is not responding"
    }
    $smokeDataDir = Join-Path $SmokeDir "data"
    if (-not (Test-Path -LiteralPath $smokeDataDir)) {
        throw "Portable smoke test failed: portable data\ directory was not created in $SmokeDir"
    }
    Write-Host "[OK] Portable smoke test passed (PID $($smokeProc.Id) alive & Responding, portable data\ created)" -ForegroundColor Green
} finally {
    if ($smokeProc -and -not $smokeProc.HasExited) {
        Stop-Process -Id $smokeProc.Id -Force -ErrorAction SilentlyContinue
        Start-Sleep -Milliseconds 400
    }
    Get-Process -Name "msedgewebview2" -ErrorAction SilentlyContinue | Where-Object {
        $_.Path -and $_.Path.StartsWith($SmokeDir, [System.StringComparison]::OrdinalIgnoreCase)
    } | Stop-Process -Force -ErrorAction SilentlyContinue

    for ($attempt = 1; $attempt -le 6; $attempt++) {
        if (-not (Test-Path -LiteralPath $SmokeDir)) { break }
        try {
            Remove-Item -LiteralPath $SmokeDir -Recurse -Force -ErrorAction Stop
        } catch {
            Start-Sleep -Milliseconds 500
        }
    }
    if (Test-Path -LiteralPath $SmokeDir) {
        Write-Warning "Could not fully remove temp smoke dir: $SmokeDir"
    } else {
        Write-Host "[OK] Temp smoke dir cleaned: $SmokeDir" -ForegroundColor Green
    }
}

Write-Host "=== Release $Version ready in $ReleaseDir ===" -ForegroundColor Green
Get-ChildItem -Path $ReleaseDir -File | Format-Table Name, Length
