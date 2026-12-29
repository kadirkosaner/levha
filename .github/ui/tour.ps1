. "$PSScriptRoot\drive.ps1"
Start-Process "$PWD\run\Levha.exe"; Place
Shot '01-welcome'; Click 455 361; Click 860 575; Start-Sleep 1; Shot '02-board'
Click 823 117; Click 380 200; Shot '03-card'; Keys '{ESC}'; Keys '{ESC}'
RClick 380 200; Shot '04-rightclick'; Keys '{ESC}'
Click 389 72; Shot '05-calendar'; Click 474 72; Shot '06-table'; Click 560 72; Shot '07-summary'; Click 301 72
Click 100 103; Shot '08-today'; Click 60 177
Keys '^p'; Shot '09-palette'; Keys '{ESC}'
Keys '^,'; Shot '10-settings'; Keys '{ESC}'
Keys '^%( )'; Start-Sleep 2; Shot '11-quickadd'; Keys '{ESC}'
Get-ChildItem "$env:APPDATA\Levha" -Recurse | Select-Object FullName, Length | Format-Table -AutoSize
$p = Get-Process Levha; [void]$p.CloseMainWindow(); Start-Sleep 4; Shot '12-closed'
"after close, still running: $([bool](Get-Process Levha -ErrorAction SilentlyContinue))"
