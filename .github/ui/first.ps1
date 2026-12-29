. "$PSScriptRoot\drive.ps1"
Start-Process "$PWD\run\Levha.exe"; Place
Shot '01-welcome'; Keys '{ENTER}'; Start-Sleep 1; Shot '02-board'
Click 380 230; Shot '03-card'; Keys '{ESC}'; Keys '{ESC}'
RClick 380 230; Shot '04-rightclick'; Keys '{ESC}'
Keys '^,'; Shot '05-settings'
(Get-Process Levha).Path; [Windows.Forms.Screen]::PrimaryScreen.Bounds.ToString()
