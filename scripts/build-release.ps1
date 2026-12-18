$ErrorActionPreference = "Stop"

$Root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$DesktopDir = Join-Path $Root "apps\desktop"
$InstallerUiDir = Join-Path $Root "apps\installer-ui"
$ReleaseDir = Join-Path $Root "dist-release"
$TargetReleaseDir = Join-Path $Root "target\release"
$TargetExe = Join-Path $TargetReleaseDir "malvision-desktop.exe"
$TargetUiExe = Join-Path $TargetReleaseDir "malvision-installer-ui.exe"
$TargetBootExe = Join-Path $TargetReleaseDir "malvision-installer-bootstrap.exe"
$TargetWebView2Dll = Join-Path $TargetReleaseDir "WebView2Loader.dll"
$SetupStageDir = Join-Path $Root "target\setup-stage"
$Version = "2.0.0"

$SystemDllAllowlist = @(
    "kernel32.dll", "user32.dll", "gdi32.dll", "advapi32.dll", "shell32.dll",
    "ole32.dll", "oleaut32.dll", "ntdll.dll", "msvcrt.dll", "bcrypt.dll",
    "bcryptprimitives.dll", "comctl32.dll", "comdlg32.dll", "crypt32.dll",
    "dwmapi.dll", "imm32.dll", "iphlpapi.dll", "netapi32.dll", "propsys.dll",
    "psapi.dll", "rpcrt4.dll", "secur32.dll", "shcore.dll", "shlwapi.dll",
    "userenv.dll", "uxtheme.dll", "version.dll", "winhttp.dll", "winmm.dll",
    "ws2_32.dll", "wtsapi32.dll", "dbghelp.dll", "powrprof.dll", "mswsock.dll",
    "synchronization.dll", "api-ms-win-core-synch-l1-2-0.dll"
)

function Assert-EmbeddedBundle {
    param([string]$AppDir, [string]$ExePath, [string]$Label)
    $JsBundle = Get-ChildItem (Join-Path $AppDir "dist\assets\index-*.js") | Select-Object -First 1
    if (-not $JsBundle) {
        throw "Missing dist/assets/index-*.js bundle for $Label"
    }
    $Bytes = [System.IO.File]::ReadAllBytes($ExePath)
    $Ascii = [System.Text.Encoding]::ASCII.GetString($Bytes)
    if (-not $Ascii.Contains($JsBundle.Name)) {
        throw "Embedded bundle check failed for ${Label}: $($JsBundle.Name) not found in $ExePath"
    }
    Write-Host "[OK] Embedded bundle verified ($Label): $($JsBundle.Name)" -ForegroundColor Green
}

Write-Host "=== Malvision $Version — Release Build & Packaging ===" -ForegroundColor Cyan

Get-Process -Name "malvision-desktop", "Malvision", "malvision-installer-ui" -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 300

Write-Host "[1/9] TypeScript & Vite builds (desktop + installer-ui)..." -ForegroundColor Yellow
foreach ($appDir in @($DesktopDir, $InstallerUiDir)) {
    Push-Location $appDir
    try {
        npx tsc --noEmit
        if ($LASTEXITCODE -ne 0) { throw "tsc --noEmit failed in $appDir ($LASTEXITCODE)" }
        npm run build
        if ($LASTEXITCODE -ne 0) { throw "npm run build failed in $appDir ($LASTEXITCODE)" }
    } finally {
        Pop-Location
    }
}

Push-Location $Root
try {
    Write-Host "[2/9] cargo fmt --check..." -ForegroundColor Yellow
    cargo fmt --all --check
    if ($LASTEXITCODE -ne 0) { throw "cargo fmt failed ($LASTEXITCODE)" }

    Write-Host "[3/9] cargo clippy --workspace..." -ForegroundColor Yellow
    cargo clippy --workspace --all-targets -- -D warnings
    if ($LASTEXITCODE -ne 0) { throw "cargo clippy failed ($LASTEXITCODE)" }

    Write-Host "[4/9] cargo test --workspace..." -ForegroundColor Yellow
    cargo test --workspace
    if ($LASTEXITCODE -ne 0) { throw "cargo test failed ($LASTEXITCODE)" }

    Write-Host "[5/9] cargo build --release (desktop + installer-ui)..." -ForegroundColor Yellow
    cargo build --release -p malvision-desktop -p malvision-installer-ui
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed ($LASTEXITCODE)" }
} finally {
    Pop-Location
}

foreach ($req in @($TargetExe, $TargetUiExe, $TargetWebView2Dll)) {
    if (-not (Test-Path -LiteralPath $req)) {
        throw "Missing required release artifact: $req"
    }
}

$SiblingDlls = Get-ChildItem -Path $TargetReleaseDir -Filter "*.dll" -File | Sort-Object Name
Write-Host "[OK] Bundled DLLs detected: $(($SiblingDlls | Select-Object -ExpandProperty Name) -join ', ')" -ForegroundColor Green

Assert-EmbeddedBundle -AppDir $DesktopDir -ExePath $TargetExe -Label "desktop"
Assert-EmbeddedBundle -AppDir $InstallerUiDir -ExePath $TargetUiExe -Label "installer-ui"

Write-Host "[6/9] Generating standalone, portable & Setup.exe artifacts..." -ForegroundColor Yellow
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

# Setup.exe (bootstrapper pur Rust auto-extractible embarquant UI + WebView2Loader.dll + payload.zip)
if (Test-Path -LiteralPath $SetupStageDir) {
    Remove-Item -LiteralPath $SetupStageDir -Recurse -Force
}
New-Item -ItemType Directory -Path $SetupStageDir | Out-Null
$PayloadContentDir = Join-Path $SetupStageDir "_payload_files"
New-Item -ItemType Directory -Path $PayloadContentDir | Out-Null
Copy-Item -LiteralPath $TargetExe -Destination (Join-Path $PayloadContentDir "Malvision.exe") -Force
foreach ($dll in $SiblingDlls) {
    Copy-Item -LiteralPath $dll.FullName -Destination (Join-Path $PayloadContentDir $dll.Name) -Force
}
$PayloadZip = Join-Path $SetupStageDir "payload.zip"
Compress-Archive -Path (Join-Path $PayloadContentDir "*") -DestinationPath $PayloadZip -Force
Remove-Item -LiteralPath $PayloadContentDir -Recurse -Force

Copy-Item -LiteralPath $TargetUiExe -Destination (Join-Path $SetupStageDir "malvision-installer-ui.exe") -Force
Copy-Item -LiteralPath $TargetWebView2Dll -Destination (Join-Path $SetupStageDir "WebView2Loader.dll") -Force

$SetupExe = Join-Path $ReleaseDir "Malvision-$Version-Setup.exe"
$env:MALVISION_SETUP_STAGE_DIR = $SetupStageDir
Push-Location $Root
try {
    cargo build --release -p malvision-installer-bootstrap
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release -p malvision-installer-bootstrap failed ($LASTEXITCODE)" }
} finally {
    Remove-Item Env:MALVISION_SETUP_STAGE_DIR -ErrorAction SilentlyContinue
    Pop-Location
}
if (-not (Test-Path -LiteralPath $TargetBootExe)) {
    throw "Missing bootstrapper binary: $TargetBootExe"
}
Copy-Item -LiteralPath $TargetBootExe -Destination $SetupExe -Force
Remove-Item -LiteralPath $SetupStageDir -Recurse -Force

Write-Host "[7/9] PE & UAC manifest audit of Malvision-$Version-Setup.exe..." -ForegroundColor Yellow
$SetupInfo = Get-Item -LiteralPath $SetupExe
if ($SetupInfo.Length -lt 10MB) {
    throw "Setup.exe is unexpectedly small ($($SetupInfo.Length) bytes)"
}
$ObjdumpOut = objdump -p $SetupExe
if ($LASTEXITCODE -ne 0) { throw "objdump failed on $SetupExe" }
$ImportedDlls = @()
foreach ($line in $ObjdumpOut) {
    if ($line -match 'DLL Name:\s*(\S+)') {
        $ImportedDlls += $Matches[1].ToLowerInvariant()
    }
}
$ImportedDlls = $ImportedDlls | Sort-Object -Unique
$NonSystemDlls = @()
foreach ($dllName in $ImportedDlls) {
    $isApiSet = $dllName.StartsWith("api-ms-win-") -or $dllName.StartsWith("ext-ms-win-")
    if (-not $isApiSet -and ($SystemDllAllowlist -notcontains $dllName)) {
        $NonSystemDlls += $dllName
    }
}
if ($NonSystemDlls.Count -gt 0) {
    throw "Setup.exe imports non-system DLL(s): $($NonSystemDlls -join ', ')"
}
$SetupAscii = [System.Text.Encoding]::ASCII.GetString([System.IO.File]::ReadAllBytes($SetupExe))
if (-not $SetupAscii.Contains("requireAdministrator")) {
    throw "Setup.exe is missing requireAdministrator UAC manifest"
}
Write-Host "[OK] Setup.exe PE audit passed: 0 non-system DLLs ($($ImportedDlls -join ', ')), requireAdministrator present, size=$($SetupInfo.Length) B" -ForegroundColor Green

Write-Host "[8/9] Generating latest.json & SHA256SUMS.txt..." -ForegroundColor Yellow
$SetupHash = (Get-FileHash -Path $SetupExe -Algorithm SHA256).Hash.ToLowerInvariant()
$PortableHash = (Get-FileHash -Path $PortableZip -Algorithm SHA256).Hash.ToLowerInvariant()
$PortableSize = (Get-Item -LiteralPath $PortableZip).Length
$ReleaseNotesPath = Join-Path $Root "RELEASE_NOTES_v$Version.md"
$ReleaseNotes = if (Test-Path -LiteralPath $ReleaseNotesPath) {
    Get-Content -LiteralPath $ReleaseNotesPath -Raw -Encoding UTF8
} else {
    "Malvision $Version"
}

$ManifestObj = [ordered]@{
    version  = $Version
    pub_date = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
    notes    = $ReleaseNotes.Trim()
    setup    = [ordered]@{
        url               = "Malvision-$Version-Setup.exe"
        sha256            = $SetupHash
        size              = $SetupInfo.Length
        signature_ed25519 = $null
    }
    portable = [ordered]@{
        url               = "Malvision-$Version-win-x64-portable.zip"
        sha256            = $PortableHash
        size              = $PortableSize
        signature_ed25519 = $null
    }
}
$LatestJsonPath = Join-Path $ReleaseDir "latest.json"
$ManifestJson = $ManifestObj | ConvertTo-Json -Depth 5
[System.IO.File]::WriteAllText($LatestJsonPath, $ManifestJson, (New-Object System.Text.UTF8Encoding($false)))

$ShaFile = Join-Path $ReleaseDir "SHA256SUMS.txt"
$ShaLines = @()
Get-ChildItem -Path $ReleaseDir -File | Sort-Object Name | ForEach-Object {
    if ($_.Name -ne "SHA256SUMS.txt") {
        $h = (Get-FileHash -Path $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
        $ShaLines += "$h  $($_.Name)"
    }
}
Set-Content -Path $ShaFile -Value $ShaLines -Encoding ASCII

Write-Host "[9/9] Portable smoke test in isolated temp directory..." -ForegroundColor Yellow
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
Get-ChildItem -Path $ReleaseDir -File | Sort-Object Name | Format-Table Name, Length
