$ErrorActionPreference = "Stop"
if ($env:GITHUB_ACTIONS -ne "true") { throw "Run only in GitHub Actions" }
$exe = (Resolve-Path target/release/mdpeek.exe).Path
$results = foreach ($run in 1..3) {
    $watch = [Diagnostics.Stopwatch]::StartNew()
    $app = Start-Process -FilePath $exe -PassThru
    try {
        while ($app.MainWindowHandle -eq 0 -and $watch.Elapsed.TotalSeconds -lt 25) {
            if ($app.HasExited) { throw "MDpeek closed during startup" }
            Start-Sleep -Milliseconds 50
            $app.Refresh()
        }
        if ($app.MainWindowHandle -eq 0) { throw "No desktop window after 25 seconds" }
        $startup = $watch.ElapsedMilliseconds
        Start-Sleep -Seconds 2
        $app.Refresh()
        [PSCustomObject]@{ run=$run; window_ms=$startup; main_process_working_set_mib=[Math]::Round($app.WorkingSet64/1MB,1) }
    } finally {
        if (!$app.HasExited) {
            $null = $app.CloseMainWindow()
            if (!$app.WaitForExit(5000)) { $app.Kill() }
        }
    }
}
$results | ConvertTo-Json | Set-Content benchmark.json
$results | Format-Table | Out-String | Add-Content $env:GITHUB_STEP_SUMMARY
