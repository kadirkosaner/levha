. "$PSScriptRoot\drive.ps1"
$ErrorActionPreference = 'Continue'
Get-ChildItem run | Format-Table Name, Length
function Try-Run($name) {
  $env:RUST_BACKTRACE = '1'
  $p = Start-Process "$PWD\run\Levha.exe" -PassThru -RedirectStandardError "$PWD\shots\$name.err" -RedirectStandardOutput "$PWD\shots\$name.out"
  $null = $p.Handle
  Start-Sleep 8; Shot "0-$name"
  "== $name exited=$($p.HasExited) code=$($p.ExitCode)"; Get-Content "shots\$name.err" | Select-Object -First 30
  if (-not $p.HasExited) { $p.Kill(); Start-Sleep 1 }
}
Try-Run 'mesa'
$env:GALLIUM_DRIVER = 'llvmpipe'; Try-Run 'llvmpipe'
New-Item -ItemType Directory off | Out-Null; Move-Item run\*.dll off; Try-Run 'plain'
Get-WinEvent -FilterHashtable @{LogName='Application'; Id=1000} -MaxEvents 3 -ErrorAction SilentlyContinue | ForEach-Object Message
