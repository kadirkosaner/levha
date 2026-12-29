. "$PSScriptRoot\drive.ps1"
Start-Process "$PWD\run\Levha.exe"; Place
Shot '01-welcome'; Click 455 361; Keys '{ENTER}'; Start-Sleep 1; Shot '02-board'
Click 380 230; Shot '03-card'; Keys '{ESC}'; Keys '{ESC}'
RClick 380 230; Shot '04-rightclick'; Keys '{ESC}'
Keys '^,'; Shot '05-settings'; Click 290 635; Start-Sleep 5; Shot '06-about'
Get-Process Levha | Select-Object Id, Path | Format-List
