# Install AgentGloss on Windows from GitHub Releases.
[CmdletBinding()]
param(
    [string]$Version = "latest",
    [string]$Dir = $(if ($env:AGENTGLOSS_INSTALL_DIR) { $env:AGENTGLOSS_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "agentgloss\bin" })
)

$ErrorActionPreference = "Stop"

$Target = "x86_64-pc-windows-msvc"
$Asset = "agentgloss-$Target.zip"
$Base = if ($env:AGENTGLOSS_RELEASE_BASE) { $env:AGENTGLOSS_RELEASE_BASE.TrimEnd('/') } else { "https://github.com/AgingChan/agentgloss/releases" }

if ($Version -eq "latest") {
    $Url = "$Base/latest/download"
} elseif ($Version.StartsWith("v")) {
    $Url = "$Base/download/$Version"
} else {
    $Url = "$Base/download/v$Version"
}

$Tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("agentgloss-install-" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $Tmp | Out-Null

try {
    $ArchivePath = Join-Path $Tmp $Asset
    $SumsPath = Join-Path $Tmp "SHA256SUMS"

    Write-Host "Downloading $Asset from $Url..."
    Invoke-WebRequest -Uri "$Url/$Asset" -OutFile $ArchivePath -UseBasicParsing
    Invoke-WebRequest -Uri "$Url/SHA256SUMS" -OutFile $SumsPath -UseBasicParsing

    $Expected = $null
    foreach ($Line in Get-Content -Path $SumsPath) {
        if ($Line -match '^([0-9a-fA-F]{64})\s+\*?(.+)$') {
            if ($Matches[2].Trim() -eq $Asset) {
                $Expected = $Matches[1].ToLowerInvariant()
                break
            }
        }
    }
    if (-not $Expected) {
        throw "install.ps1: no checksum for $Asset in SHA256SUMS"
    }

    $Actual = (Get-FileHash -Path $ArchivePath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($Actual -ne $Expected) {
        throw "install.ps1: checksum mismatch for $Asset (expected $Expected, got $Actual)"
    }

    $ExtractDir = Join-Path $Tmp "extract"
    Expand-Archive -Path $ArchivePath -DestinationPath $ExtractDir -Force

    $Binary = Join-Path $ExtractDir "agloss.exe"
    if (-not (Test-Path $Binary)) {
        throw "install.ps1: archive did not contain agloss.exe"
    }

    New-Item -ItemType Directory -Path $Dir -Force | Out-Null
    Copy-Item -Path $Binary -Destination (Join-Path $Dir "agloss.exe") -Force
    Copy-Item -Path $Binary -Destination (Join-Path $Dir "agentgloss.exe") -Force

    Write-Host "Installed $(Join-Path $Dir 'agloss.exe') (and agentgloss.exe alias)"

    $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $Entries = if ($UserPath) { $UserPath -split ';' } else { @() }
    if ($Entries -notcontains $Dir) {
        Write-Host "Add '$Dir' to your user PATH, or run:"
        Write-Host "  [Environment]::SetEnvironmentVariable('Path', `"$Dir;`" + [Environment]::GetEnvironmentVariable('Path','User'), 'User')"
    }
} finally {
    if (Test-Path $Tmp) {
        Remove-Item -Path $Tmp -Recurse -Force -ErrorAction SilentlyContinue
    }
}
