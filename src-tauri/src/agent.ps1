Add-Type -AssemblyName System.Windows.Forms
Add-Type -Namespace Sky -Name In -MemberDefinition @'
[DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
[DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
[DllImport("user32.dll")] public static extern void mouse_event(uint f, int x, int y, int d, int e);
'@
[void][Sky.In]::SetProcessDPIAware()
# Mouse in the top-left corner = emergency stop
$now = [System.Windows.Forms.Cursor]::Position
if ($now.X -lt 5 -and $now.Y -lt 5) { exit 2 }
$area = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$x = [int]($area.Width * [int]$env:SKY_X / 1000)
$y = [int]($area.Height * [int]$env:SKY_Y / 1000)
$shell = New-Object -ComObject WScript.Shell
switch ($env:SKY_MODE) {
    'rightclick' { [void][Sky.In]::SetCursorPos($x, $y); [Sky.In]::mouse_event(8,0,0,0,0); [Sky.In]::mouse_event(16,0,0,0,0) }
  'click' { [void][Sky.In]::SetCursorPos($x, $y); [Sky.In]::mouse_event(2,0,0,0,0); [Sky.In]::mouse_event(4,0,0,0,0) }
  'type' { Set-Clipboard -Value $env:SKY_ARG; $shell.SendKeys('^v') }
  'scroll' {
    [void][Sky.In]::SetCursorPos([int]($area.Width / 2), [int]($area.Height / 2))
    $d = if ($env:SKY_ARG -eq 'up') { 600 } else { -600 }
    [Sky.In]::mouse_event(2048,0,0,$d,0)
  }
  'key' {
    $keys = @{ enter='{ENTER}'; tab='{TAB}'; escape='{ESC}'; search='^k'; address='^l'; start='^{ESC}' }
    if (-not $keys[$env:SKY_ARG]) { exit 1 }
    $shell.SendKeys($keys[$env:SKY_ARG])
  }
}
