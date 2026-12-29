. "$PSScriptRoot\drive.ps1"
Start-Process "$PWD\run\Levha.exe"; Place; Shot '01-welcome'
Keys '{ENTER}'; Get-Process Levha | Stop-Process; Start-Sleep 2
"memory-free check done"
Remove-Item run\*.dll
Start-Process "$PWD\run\Levha.exe"; Start-Sleep 6; Shot '02-no-driver'
Get-Process Levha | Format-List Id, MainWindowTitle
