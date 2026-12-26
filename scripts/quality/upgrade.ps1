param([Parameter(Mandatory)][string]$Installer)
$ErrorActionPreference = "Stop"
if ($env:GITHUB_ACTIONS -ne "true" -or $env:RUNNER_OS -ne "Windows") { throw "Runner only" }
# Build the delta from the most recent stable installer preceding this tag.
if ($env:RELEASE_TAG -notmatch '^v\d+\.\d+\.\d+$') { throw "Invalid release version" }
$version = [version]$env:RELEASE_TAG.Substring(1)
$releases = Invoke-RestMethod "https://api.github.com/repos/sanketpatel32/Mdpeek/releases?per_page=30" -Headers @{Authorization="Bearer $env:GH_TOKEN"}
$previous = $releases | Where-Object {
    !$_.draft -and !$_.prerelease -and $_.tag_name -match '^v\d+\.\d+\.\d+$' -and [version]$_.tag_name.Substring(1) -lt $version
} | Sort-Object { [version]$_.tag_name.Substring(1) } -Descending | Select-Object -First 1
if (!$previous) { throw "Missing previous stable version" }
$tag = $previous.tag_name
$name = "mdpeek-$($tag.Substring(1))-setup.exe"
$digest = ($previous.assets | Where-Object name -eq $name).digest
if ($digest -notmatch '^sha256:[a-f0-9]{64}$') { throw "Missing release digest" }
$old = Join-Path $env:RUNNER_TEMP $name
Invoke-WebRequest "https://github.com/sanketpatel32/Mdpeek/releases/download/$tag/$name" -OutFile $old
if ((Get-FileHash $old).Hash -ne $digest.Substring(7)) { throw "Baseline checksum mismatch" }
Write-Host "Verified previous release $tag"
Remove-Item Env:GH_TOKEN
$program = "C:\Program Files\mdpeek\mdpeek.exe"
function Install-MdpeekTestBuild([string]$Path) {
    $proc = Start-Process -FilePath $Path -ArgumentList "/S" -PassThru -Wait -WindowStyle Hidden
    if ($proc.ExitCode -ne 0) { throw "Setup failed with code $($proc.ExitCode)" }
    return (Get-FileHash $program).Hash
}
$baseline = Install-MdpeekTestBuild $old
$image = (Resolve-Path "nsis-build/mdpeek-$version-update.exe").Path
node scripts/delta.mjs $program $image "$Installer.delta" $Installer
if ($LASTEXITCODE -ne 0) { throw "Invalid update delta" }
$expected = (Get-FileHash "nsis-build/mdpeek.exe").Hash
foreach ($package in @($image, $Installer)) {
    if ((Install-MdpeekTestBuild $package) -ne $expected) { throw "Upgrade failed for $package" }
    if (Test-Path "C:\Program Files\mdpeek\update-base.bin") { throw "Old installer cache remained" }
    if ((Install-MdpeekTestBuild $old) -ne $baseline) { throw "Rollback failed" }
}
$uninstall = Start-Process "C:\Program Files\mdpeek\uninstall.exe" -ArgumentList "/S" -PassThru -Wait -WindowStyle Hidden
if ($uninstall.ExitCode -ne 0 -or (Test-Path $program)) { throw "Uninstall after rollback failed" }
