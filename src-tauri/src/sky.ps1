$mode = $env:SKY_MODE
$arg = $env:SKY_ARG
$shell = New-Object -ComObject WScript.Shell
if ($mode -eq 'type') {
  Start-Sleep -Milliseconds 900
  Set-Clipboard -Value $arg
  $shell.SendKeys('^v')
  exit 0
}
if ($mode -eq 'calc') {
  Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
  Start-Process calc.exe
  $ae = [System.Windows.Automation.AutomationElement]
  $byName = New-Object System.Windows.Automation.PropertyCondition($ae::NameProperty, 'Calculator')
  foreach ($i in 1..20) {
    Start-Sleep -Milliseconds 300
    $w = $ae::RootElement.FindFirst('Children', $byName)
    if ($w) { break }
  }
  if (-not $w) { exit 1 }
  Start-Sleep -Milliseconds 700
  $ids = @{ '+' = 'plusButton'; '-' = 'minusButton'; '*' = 'multiplyButton'; '/' = 'divideButton'; '.' = 'decimalSeparatorButton' }
  $keys = @('clearButton')
  foreach ($c in $arg.ToCharArray()) {
    if ([char]::IsDigit($c)) { $keys += "num${c}Button" } else { $keys += $ids["$c"] }
  }
  $keys += 'equalButton'
  foreach ($k in $keys) {
    $byId = New-Object System.Windows.Automation.PropertyCondition($ae::AutomationIdProperty, $k)
    $b = $w.FindFirst('Descendants', $byId)
    if (-not $b) { if ($k -eq 'clearButton') { continue }; exit 1 }
    $b.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
    Start-Sleep -Milliseconds 80
  }
  exit 0
}
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -Namespace Sky -Name Win -MemberDefinition @'
[DllImport("user32.dll")] public static extern System.IntPtr GetForegroundWindow();
[DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
[DllImport("user32.dll")] public static extern void mouse_event(uint f, uint x, uint y, uint d, int e);
'@
Start-Sleep -Milliseconds 900
$ae = [System.Windows.Automation.AutomationElement]
$isButton = New-Object System.Windows.Automation.PropertyCondition($ae::ControlTypeProperty, [System.Windows.Automation.ControlType]::Button)
$windows = @($ae::FromHandle([Sky.Win]::GetForegroundWindow()))
$windows += @($ae::RootElement.FindAll('Children', [System.Windows.Automation.Condition]::TrueCondition))
foreach ($exact in $true, $false) {
  foreach ($w in $windows) {
    if ($w.Current.Name -eq 'SkyPilot') { continue }
    $buttons = $w.FindAll('Descendants', $isButton)
    foreach ($label in $arg.Split('|')) {
      foreach ($b in $buttons) {
        $name = $b.Current.Name
        if (($exact -and $name -eq $label) -or (-not $exact -and $name -like "$label*")) {
          try { $b.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke() }
          catch {
            $p = $b.GetClickablePoint()
            [void][Sky.Win]::SetCursorPos([int]$p.X, [int]$p.Y)
            [Sky.Win]::mouse_event(2, 0, 0, 0, 0)
            [Sky.Win]::mouse_event(4, 0, 0, 0, 0)
          }
          exit 0
        }
      }
    }
  }
}
exit 1
