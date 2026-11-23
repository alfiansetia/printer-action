$ErrorActionPreference = 'Stop'

Add-Type -AssemblyName PresentationFramework
$sourceExe = Join-Path $PSScriptRoot 'printer-action.exe'
if (-not (Test-Path -LiteralPath $sourceExe)) {
    [System.Windows.MessageBox]::Show('File printer-action.exe tidak ditemukan di paket installer.', 'Printer Action', 'OK', 'Error') | Out-Null
    exit 1
}

$installDir = Join-Path $env:LOCALAPPDATA 'Programs\Printer Action'
$startMenuDir = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Printer Action'
$desktop = [Environment]::GetFolderPath('Desktop')
$exePath = Join-Path $installDir 'printer-action.exe'
$uninstallScript = Join-Path $installDir 'Uninstall-PrinterAction.ps1'
$uninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\PrinterAction'

try {
    New-Item -ItemType Directory -Path $installDir -Force | Out-Null
    New-Item -ItemType Directory -Path $startMenuDir -Force | Out-Null
    Copy-Item -LiteralPath $sourceExe -Destination $exePath -Force

    @'
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName PresentationFramework
$name = 'Printer Action'
$installDir = Split-Path -Parent $PSCommandPath
$startMenuDir = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Printer Action'
$desktopShortcut = Join-Path ([Environment]::GetFolderPath('Desktop')) "$name.lnk"
$startShortcut = Join-Path $startMenuDir "$name.lnk"
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\PrinterAction'
$answer = [System.Windows.MessageBox]::Show('Hapus Printer Action dari komputer ini?', $name, 'YesNo', 'Question')
if ($answer -eq 'Yes') {
    Remove-Item -LiteralPath $desktopShortcut -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $startShortcut -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $startMenuDir -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $key -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $installDir -Recurse -Force -ErrorAction SilentlyContinue
}
'@ | Set-Content -LiteralPath $uninstallScript -Encoding UTF8

    $shell = New-Object -ComObject WScript.Shell
    foreach ($shortcutPath in @((Join-Path $startMenuDir 'Printer Action.lnk'), (Join-Path $desktop 'Printer Action.lnk'))) {
        $shortcut = $shell.CreateShortcut($shortcutPath)
        $shortcut.TargetPath = $exePath
        $shortcut.WorkingDirectory = $installDir
        $shortcut.Description = 'Tombol virtual maju dan mundur kertas printer dot-matrix'
        $shortcut.Save()
    }

    $uninstallCommand = "powershell.exe -NoProfile -ExecutionPolicy Bypass -File `"$uninstallScript`""
    New-Item -Path $uninstallKey -Force | Out-Null
    Set-ItemProperty -Path $uninstallKey -Name DisplayName -Value 'Printer Action'
    Set-ItemProperty -Path $uninstallKey -Name DisplayVersion -Value '0.2.0'
    Set-ItemProperty -Path $uninstallKey -Name Publisher -Value 'Printer Action'
    Set-ItemProperty -Path $uninstallKey -Name InstallLocation -Value $installDir
    Set-ItemProperty -Path $uninstallKey -Name UninstallString -Value $uninstallCommand
    Set-ItemProperty -Path $uninstallKey -Name NoModify -Type DWord -Value 1
    Set-ItemProperty -Path $uninstallKey -Name NoRepair -Type DWord -Value 1

    $launch = [System.Windows.MessageBox]::Show('Printer Action berhasil dipasang. Jalankan sekarang?', 'Printer Action', 'YesNo', 'Information')
    if ($launch -eq 'Yes') { Start-Process -FilePath $exePath }
} catch {
    [System.Windows.MessageBox]::Show("Instalasi gagal:`n$($_.Exception.Message)", 'Printer Action', 'OK', 'Error') | Out-Null
    exit 1
}
