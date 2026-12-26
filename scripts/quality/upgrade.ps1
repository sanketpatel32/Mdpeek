param([Parameter(Mandatory)][string]$Installer)
$ErrorActionPreference = "Stop"
if ($env:GITHUB_ACTIONS -ne "true" -or $env:RUNNER_OS -ne "Windows") { throw "Runner only" }
$old = Join-Path $env:RUNNER_TEMP "mdpeek-5.0.0-setup.exe"
Invoke-WebRequest "https://github.com/sanketpatel32/Mdpeek/releases/download/v5.0.0/mdpeek-5.0.0-setup.exe" -OutFile $old
if ((Get-FileHash $old).Hash -ne "b2c97f8749a42150947f306a60f56380f47a071d01f2fe73e71ddaebda225896") { throw "Baseline checksum mismatch" }
$program = "C:\Program Files\mdpeek\mdpeek.exe"
function Install-MdpeekTestBuild([string]$Path) {
    $proc = Start-Process -FilePath $Path -ArgumentList "/S" -PassThru -Wait -WindowStyle Hidden
    if ($proc.ExitCode -ne 0) { throw "Setup failed with code $($proc.ExitCode)" }
    return (Get-FileHash $program).Hash
}
node scripts/delta.mjs $old $Installer "$Installer.delta"
if ($LASTEXITCODE -ne 0) { throw "Invalid update delta" }
$baseline = Install-MdpeekTestBuild $old
$updated = Install-MdpeekTestBuild $Installer
if ((Get-FileHash "C:\Program Files\mdpeek\update-base.bin").Hash -ne (Get-FileHash $Installer).Hash) { throw "Update base missing" }
if ($updated -ne (Get-FileHash "nsis-build/mdpeek.exe").Hash) { throw "Upgrade failed" }
if ((Install-MdpeekTestBuild $old) -ne $baseline) { throw "Rollback failed" }
$uninstall = Start-Process "C:\Program Files\mdpeek\uninstall.exe" -ArgumentList "/S" -PassThru -Wait -WindowStyle Hidden
if ($uninstall.ExitCode -ne 0 -or (Test-Path $program)) { throw "Uninstall after rollback failed" }
