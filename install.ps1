# Checksum-verifying Windows PowerShell installer for blindgate release zip archives.
[CmdletBinding()]
param(
    [string]$Version = $(if ($env:BLINDGATE_VERSION) { $env:BLINDGATE_VERSION } else { "latest" }),
    [string]$InstallDir = $(if ($env:BLINDGATE_INSTALL_DIR) { $env:BLINDGATE_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "blindgate\bin" })
)

$ErrorActionPreference = "Stop"
$Repo = "david-engelmann/blindgate"
$Bin = "blindgate"
$Target = "x86_64-pc-windows-msvc"

if ($Version -eq "latest") {
    $ApiUrl = if ($env:BLINDGATE_RELEASES_API) { $env:BLINDGATE_RELEASES_API } else { "https://api.github.com/repos/$Repo/releases/latest" }
    $Headers = @{ "User-Agent" = "blindgate-installer" }
    if ($env:GITHUB_TOKEN -and $ApiUrl -like "https://api.github.com/*") {
        $Headers["Authorization"] = "Bearer $($env:GITHUB_TOKEN)"
    }
    $Release = Invoke-RestMethod -Uri $ApiUrl -Headers $Headers
    $Tag = $Release.tag_name
} elseif ($Version.StartsWith("v")) {
    $Tag = $Version
} else {
    $Tag = "v$Version"
}

if ([string]::IsNullOrWhiteSpace($Tag) -or $Tag -notmatch "^v[A-Za-z0-9._+-]+$") {
    throw "blindgate install error, invalid release tag '$Tag'"
}

$Archive = "$Bin-$Tag-$Target.zip"
$BaseUrl = if ($env:BLINDGATE_RELEASE_BASE_URL) { $env:BLINDGATE_RELEASE_BASE_URL } else { "https://github.com/$Repo/releases/download/$Tag" }
$TmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("blindgate-install-" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $TmpDir | Out-Null

try {
    $ArchivePath = Join-Path $TmpDir $Archive
    $ChecksumPath = Join-Path $TmpDir "$Archive.sha256"

    Invoke-WebRequest -Uri "$BaseUrl/$Archive" -OutFile $ArchivePath -UseBasicParsing
    Invoke-WebRequest -Uri "$BaseUrl/$Archive.sha256" -OutFile $ChecksumPath -UseBasicParsing

    $Expected = ((Get-Content -Raw -Path $ChecksumPath).Trim() -split "\s+")[0].ToLowerInvariant()
    if ([string]::IsNullOrWhiteSpace($Expected)) {
        throw "blindgate install error, checksum file $Archive.sha256 is empty"
    }

    $Actual = (Get-FileHash -Path $ArchivePath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($Expected -ne $Actual) {
        throw "blindgate install error, SHA-256 mismatch for $Archive (expected $Expected, got $Actual)"
    }

    $ExtractDir = Join-Path $TmpDir "extracted"
    Expand-Archive -Path $ArchivePath -DestinationPath $ExtractDir -Force

    New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
    Copy-Item -Path (Join-Path $ExtractDir "$Bin.exe") -Destination (Join-Path $InstallDir "$Bin.exe") -Force

    Write-Output "installed $Bin ($Tag, $Target) to $(Join-Path $InstallDir "$Bin.exe")"
} finally {
    if (Test-Path $TmpDir) {
        Remove-Item -Recurse -Force $TmpDir
    }
}
