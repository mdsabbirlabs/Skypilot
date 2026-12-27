Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -Namespace Sky -Name Dpi -MemberDefinition '[DllImport("user32.dll")] public static extern bool SetProcessDPIAware();'
[void][Sky.Dpi]::SetProcessDPIAware()
Start-Sleep -Milliseconds 250
$area = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$full = New-Object System.Drawing.Bitmap($area.Width, $area.Height)
$g = [System.Drawing.Graphics]::FromImage($full)
$g.CopyFromScreen($area.Location, [System.Drawing.Point]::Empty, $area.Size)
$width = [Math]::Min(1100, $area.Width)
$small = New-Object System.Drawing.Bitmap($full, $width, [int]($area.Height * $width / $area.Width))
$small.Save($env:SKY_OUT, [System.Drawing.Imaging.ImageFormat]::Jpeg)
