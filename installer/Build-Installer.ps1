$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$dist = Join-Path $root 'dist'
$payload = Join-Path $dist 'payload'
$releaseExe = Join-Path $root 'target\release\printer-action.exe'
$setupExe = Join-Path $dist 'PrinterAction-Setup.exe'
$sedPath = Join-Path $dist 'PrinterAction-Setup.sed'
$iexpress = Join-Path $env:WINDIR 'System32\iexpress.exe'

Push-Location $root
try {
    & cargo build --release
    if ($LASTEXITCODE -ne 0) { throw 'Build release gagal.' }
} finally {
    Pop-Location
}

if (-not (Test-Path -LiteralPath $iexpress)) { throw 'IExpress tidak ditemukan di Windows.' }
New-Item -ItemType Directory -Path $payload -Force | Out-Null
Copy-Item -LiteralPath $releaseExe -Destination (Join-Path $payload 'printer-action.exe') -Force
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'Install-PrinterAction.ps1') -Destination (Join-Path $payload 'Install-PrinterAction.ps1') -Force

$sed = @'
[Version]
Class=IEXPRESS
SEDVersion=3
[Options]
PackagePurpose=InstallApp
ShowInstallProgramWindow=0
HideExtractAnimation=1
UseLongFileName=1
InsideCompressed=1
CAB_FixedSize=0
CAB_ResvCodeSigning=0
RebootMode=N
InstallPrompt=
DisplayLicense=
FinishMessage=
TargetName=__DIST__\PrinterAction-Setup.exe
FriendlyName=Printer Action Installer
AppLaunched=powershell.exe -NoProfile -ExecutionPolicy Bypass -File Install-PrinterAction.ps1
PostInstallCmd=<None>
AdminQuietInstCmd=
UserQuietInstCmd=
SourceFiles=SourceFiles
[SourceFiles]
SourceFiles0=__PAYLOAD__
[SourceFiles0]
%FILE0%=
%FILE1%=
[Strings]
FILE0="printer-action.exe"
FILE1="Install-PrinterAction.ps1"
'@
$sed = $sed.Replace('__DIST__', $dist).Replace('__PAYLOAD__', $payload)
Set-Content -LiteralPath $sedPath -Value $sed -Encoding ASCII
Remove-Item -LiteralPath $setupExe -Force -ErrorAction SilentlyContinue

$processExitCode = 0
& $iexpress /N /Q $sedPath
if ($LASTEXITCODE -ne $null) { $processExitCode = $LASTEXITCODE }
$deadline = (Get-Date).AddSeconds(30)
while ((-not (Test-Path -LiteralPath $setupExe)) -and (Get-Date) -lt $deadline) {
    Start-Sleep -Milliseconds 500
}
if (-not (Test-Path -LiteralPath $setupExe) -or (Get-Item -LiteralPath $setupExe).Length -lt 1000000) {
    throw "IExpress gagal membuat installer (exit code $processExitCode)."
}
Write-Host "Installer dibuat: $setupExe"
