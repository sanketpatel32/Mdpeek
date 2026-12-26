param([Parameter(Mandatory)][string]$Installer)
$ErrorActionPreference = "Stop"
if ($env:GITHUB_ACTIONS -ne "true" -or $env:RUNNER_OS -ne "Windows") { throw "Runner only" }
$old = Join-Path $env:RUNNER_TEMP "mdpeek-4.8.0-setup.exe"
Invoke-WebRequest "https://github.com/sanketpatel32/Mdpeek/releases/download/v4.8.0/mdpeek-4.8.0-setup.exe" -OutFile $old
if ((Get-FileHash $old).Hash -ne "e7a673b1b8c5236b66f97c2892ca635bec470c585ad457cd628eea6a533e7271") { throw "Baseline checksum mismatch" }
$program = "C:\Program Files\mdpeek\mdpeek.exe"
function Install-MdpeekTestBuild([string]$Path) {
    $proc = Start-Process -FilePath $Path -ArgumentList "/S" -PassThru -Wait -WindowStyle Hidden
    if ($proc.ExitCode -ne 0) { throw "Setup failed with code $($proc.ExitCode)" }
    return (Get-FileHash $program).Hash
}
$baseline = Install-MdpeekTestBuild $old
$updated = Install-MdpeekTestBuild $Installer
if ($updated -ne (Get-FileHash "nsis-build/mdpeek.exe").Hash) { throw "Upgrade failed" }
if ((Install-MdpeekTestBuild $old) -ne $baseline) { throw "Rollback failed" }
$uninstall = Start-Process "C:\Program Files\mdpeek\uninstall.exe" -ArgumentList "/S" -PassThru -Wait -WindowStyle Hidden
if ($uninstall.ExitCode -ne 0 -or (Test-Path $program)) { throw "Uninstall after rollback failed" }
