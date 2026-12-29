$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class W {
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x,int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f,int x,int y,int d,IntPtr e);
  [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h,int x,int y,int w,int hh,bool r);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref P p);
  [StructLayout(LayoutKind.Sequential)] public struct P { public int X, Y; }
}
'@
[void][W]::SetProcessDPIAware()
New-Item -ItemType Directory -Force shots, run | Out-Null
$script:o = New-Object W+P
function Shot($n) {
  $b = [Windows.Forms.Screen]::PrimaryScreen.Bounds
  $i = New-Object Drawing.Bitmap $b.Width, $b.Height
  $g = [Drawing.Graphics]::FromImage($i); $g.CopyFromScreen(0, 0, 0, 0, $i.Size); $i.Save("$PWD\shots\$n.png"); $g.Dispose(); $i.Dispose()
}
function Move($x, $y) { [void][W]::SetCursorPos($o.X + $x, $o.Y + $y); Start-Sleep -Milliseconds 350 }
function Click($x, $y) { Move $x $y; [W]::mouse_event(2,0,0,0,0); Start-Sleep -Milliseconds 120; [W]::mouse_event(4,0,0,0,0); Start-Sleep -Milliseconds 1000 }
function RClick($x, $y) { Move $x $y; [W]::mouse_event(8,0,0,0,0); Start-Sleep -Milliseconds 120; [W]::mouse_event(16,0,0,0,0); Start-Sleep -Milliseconds 1000 }
function Keys($k) { [Windows.Forms.SendKeys]::SendWait($k); Start-Sleep -Milliseconds 900 }
function Place {
  for ($i = 0; $i -lt 40; $i++) { $p = Get-Process Levha -ErrorAction SilentlyContinue | Where-Object MainWindowHandle -ne 0 | Select-Object -First 1; if ($p) { break }; Start-Sleep -Milliseconds 500 }
  if (-not $p) { Shot 'no-window'; throw 'Levha has no window' }
  [void][W]::MoveWindow($p.MainWindowHandle, 0, 0, 1024, 740, $true); [void][W]::SetForegroundWindow($p.MainWindowHandle)
  $script:o = New-Object W+P; [void][W]::ClientToScreen($p.MainWindowHandle, [ref]$script:o); Start-Sleep 2
}
