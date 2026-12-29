. "$PSScriptRoot\drive.ps1"
$old = (Get-FileHash run\Levha.exe).Hash
Start-Process "$PWD\run\Levha.exe"; Place
Keys '{ENTER}'; Start-Sleep 1; Keys '^,'; Shot '01-settings'
Click 282 356; Start-Sleep 6; Shot '02-about'
Get-ChildItem C:\Windows\Fonts\malgun*, C:\Windows\Fonts\gulim*, C:\Windows\Fonts\batang* | Select-Object Name
Get-Process Levha | Format-List Id, Path
"old $old"
