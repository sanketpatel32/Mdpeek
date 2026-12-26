# Use only the CI build and an isolated WebView profile, never a user's windows.
$ErrorActionPreference = "Stop"
if ($env:GITHUB_ACTIONS -ne "true" -or $env:RUNNER_OS -ne "Windows") { throw "Runner only" }
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
$exe = (Resolve-Path target/release/mdpeek.exe).Path
$profileDir = Join-Path $env:RUNNER_TEMP "reconnect-$([guid]::NewGuid())"
$null = New-Item -ItemType Directory $profileDir
$env:LOCALAPPDATA = $profileDir
$env:WEBVIEW2_USER_DATA_FOLDER = Join-Path $profileDir "wv"
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "--force-renderer-accessibility"
$fixture = Join-Path $profileDir "Fixture.md"
Set-Content -LiteralPath $fixture -Value "# Reconnect"
function Wait-MdpeekState([scriptblock]$Check, [string]$Reason) {
    $deadline = (Get-Date).AddSeconds(30)
    do {
        $result = & $Check
        if ($result) { return $result }
        Start-Sleep -Milliseconds 200
    } while ((Get-Date) -lt $deadline)
    throw $Reason
}
function Invoke-MdpeekButton([string]$Name) {
    $condition = [System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::NameProperty, $Name)
    $button = Wait-MdpeekState {
        $root.FindAll([System.Windows.Automation.TreeScope]::Descendants, $condition) |
            Where-Object { $_.Current.ControlType -eq [System.Windows.Automation.ControlType]::Button -and $_.Current.IsEnabled } |
            Select-Object -First 1
    } "Could not find $Name"
    if ($button.GetCurrentPropertyValue([System.Windows.Automation.AutomationElement]::IsTogglePatternAvailableProperty)) {
        $button.GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern).Toggle()
    } else {
        $button.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
    }
}
$app = Start-Process -FilePath $exe -ArgumentList "`"$fixture`"" -PassThru
try {
    $null = Wait-MdpeekState { $app.Refresh(); $app.MainWindowTitle -like "*Fixture.md*" } "Could not open fixture"
    $original = $app.MainWindowHandle
    $root = [System.Windows.Automation.AutomationElement]::FromHandle($original)
    Invoke-MdpeekButton "Terminal"
    $null = Wait-MdpeekState {
        Get-CimInstance Win32_Process -Filter "ParentProcessId = $($app.Id)" |
            Where-Object { $_.Name -in "powershell.exe","pwsh.exe","cmd.exe" }
    } "Terminal failed to start"
    foreach ($route in "button", "system") {
        if ($route -eq "button") { Invoke-MdpeekButton "Close window" }
        elseif (!$app.CloseMainWindow()) { throw "Close request failed" }
        $null = Wait-MdpeekState { $app.Refresh(); !$app.HasExited -and $app.MainWindowHandle -eq 0 } "Window did not detach"
        $wake = Start-Process -FilePath $exe -WindowStyle Hidden -PassThru
        if (!$wake.WaitForExit(10000)) { throw "Second launch did not hand off" }
        $null = Wait-MdpeekState { $app.Refresh(); $app.MainWindowHandle -eq $original } "Original window did not resume"
        Write-Host "Reconnected after $route close"
    }
    Invoke-MdpeekButton "Close terminal"
    Start-Sleep -Milliseconds 500
    if (!$app.CloseMainWindow() -or !$app.WaitForExit(10000)) { throw "Close with no terminals must exit" }
} finally {
    foreach ($proc in @($app,$wake)) {
        if ($proc -and !$proc.HasExited) { $proc.Kill($true) }
    }
}
