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
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h,IntPtr a,int x,int y,int w,int hh,uint f);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll",CharSet=CharSet.Ansi)] public static extern int ChangeDisplaySettingsA(byte[] m,int f);
  [DllImport("user32.dll",CharSet=CharSet.Ansi)] public static extern bool EnumDisplaySettingsA(string d,int n,byte[] m);
  public static string Size(int w,int h) {
    for (int n=0;;n++) { var m=new byte[156]; m[36]=156; if(!EnumDisplaySettingsA(null,n,m)) return "no mode";
      if (BitConverter.ToInt32(m,108)==w && BitConverter.ToInt32(m,112)==h) return "mode set: "+ChangeDisplaySettingsA(m,0); } }
  [StructLayout(LayoutKind.Sequential)] public struct P { public int X, Y; }
}
'@
[void][W]::SetProcessDPIAware()
New-Item -ItemType Directory -Force shots, run | Out-Null
$script:o = New-Object W+P
[W]::Size(1600, 900)
(New-Object -ComObject Shell.Application).MinimizeAll()
Start-Sleep 1
function Shot($n) {
  $b = [Windows.Forms.Screen]::PrimaryScreen.Bounds
  $i = New-Object Drawing.Bitmap $b.Width, $b.Height
  $g = [Drawing.Graphics]::FromImage($i); $g.CopyFromScreen(0, 0, 0, 0, $i.Size); $i.Save("$PWD\shots\$n.png"); $g.Dispose(); $i.Dispose()
}
function Go($x, $y) { [void][W]::SetCursorPos($o.X + $x, $o.Y + $y); Start-Sleep -Milliseconds 350 }
function Click($x, $y) { Go $x $y; [W]::mouse_event(2,0,0,0,0); Start-Sleep -Milliseconds 120; [W]::mouse_event(4,0,0,0,0); Start-Sleep -Milliseconds 1000 }
function RClick($x, $y) { Go $x $y; [W]::mouse_event(8,0,0,0,0); Start-Sleep -Milliseconds 120; [W]::mouse_event(16,0,0,0,0); Start-Sleep -Milliseconds 1000 }
function Keys($k) { [Windows.Forms.SendKeys]::SendWait($k); Start-Sleep -Milliseconds 900 }
function Place {
  for ($i = 0; $i -lt 40; $i++) { $p = Get-Process Levha -ErrorAction SilentlyContinue | Where-Object MainWindowTitle -eq 'Levha' | Select-Object -First 1; if ($p) { break }; Start-Sleep -Milliseconds 500 }
  if (-not $p) { Shot 'no-window'; throw 'Levha has no window' }
  [void][W]::SetWindowPos($p.MainWindowHandle, [IntPtr](-1), 0, 0, 1296, 859, 0x40); [void][W]::SetForegroundWindow($p.MainWindowHandle)
  $script:o = New-Object W+P; [void][W]::ClientToScreen($p.MainWindowHandle, [ref]$script:o); Start-Sleep 2
  "window $($p.MainWindowTitle), in front: $([W]::GetForegroundWindow() -eq $p.MainWindowHandle), origin $($o.X),$($o.Y)"
}
