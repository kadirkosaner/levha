. "$PSScriptRoot\drive.ps1"
"before $((Get-FileHash run\Levha.exe).Hash)"
Start-Process "$PWD\run\Levha.exe"; Place
$id = (Get-Process Levha).Id
Keys '{ENTER}'; Start-Sleep 1; Keys '^,'; Click 282 356; Start-Sleep 5
Click 520 297; Start-Sleep 2; Shot '01-updating'
for ($i = 0; $i -lt 60; $i++) { $n = Get-Process Levha -ErrorAction SilentlyContinue | Where-Object Id -ne $id; if ($n) { break }; Start-Sleep 1 }
"new process: $([bool]$n) after $i s"
Start-Sleep 5; Place; Keys '^,'; Click 282 356; Start-Sleep 5; Shot '02-after'
"after $((Get-FileHash run\Levha.exe).Hash)"
Get-ChildItem run | Format-Table Name, Length
