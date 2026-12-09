# Builds the portable version of Snipmunk: a zip with the release program and the `portable` file (see docs/portable.md).
#
#   powershell -ExecutionPolicy Bypass -File scripts\build-portable.ps1
#
# Result: dist-portable\Snipmunk_<version>_portable.zip holding
#   Snipmunk\Snipmunk.exe   the ordinary release program (one file: it needs nothing else next to it)
#   Snipmunk\portable       an empty file; its presence next to the exe turns portable mode on
#   Snipmunk\LICENSE
#   Snipmunk\README.txt
# Needs pnpm and cargo (Rust). Cargo's build folder and the temporary files of the build stay on the build drive, never on C:.
#
#   -Target     cargo's build folder (default E:\SecondDawn\snipmunk\target-release, the one build-installer.bat uses)
#   -Out        where the zip is written (default dist-portable in the project folder)
#   -SkipBuild  zip the release program that is already in <Target>\release (only after an earlier build)
param(
  [string]$Target = "E:\SecondDawn\snipmunk\target-release",
  [string]$Out = "",
  [switch]$SkipBuild
)
$ErrorActionPreference = "Stop"
$repo = Split-Path -Parent $PSScriptRoot
if (-not $Out) { $Out = Join-Path $repo "dist-portable" }

if ($Target -match '^[cC]:') { throw "the build folder must not be on C: ($Target)" }
$drive = (Split-Path -Qualifier $Target).TrimEnd(':')
$free = [math]::Floor((Get-PSDrive $drive).Free / 1GB)
Write-Host "Free space on ${drive}: $free GB"
if (-not $SkipBuild -and $free -lt 10) { throw "less than 10 GB free on ${drive}: free some space first" }

$version = (Get-Content -LiteralPath (Join-Path $repo "package.json") -Raw | ConvertFrom-Json).version
if ($version -notmatch '^\d+\.\d+\.\d+$') { throw "the version in package.json is not x.y.z: $version" }
$exe = Join-Path $Target "release\snipmunk.exe"

# --- the program ---------------------------------------------------------------------------------------------------------------
if (-not $SkipBuild) {
  Push-Location $repo
  try {
    $env:CARGO_TARGET_DIR = $Target
    # Temporary files of the build (rustc, the linker, Node) go to the build drive as well.
    $tmp = Join-Path $Target "tmp"
    New-Item -ItemType Directory -Force $tmp | Out-Null
    $env:TEMP = $tmp
    $env:TMP = $tmp
    # (the tools write their progress to the error stream: that is not a failure)
    $ErrorActionPreference = "Continue"
    & pnpm install --frozen-lockfile
    if ($LASTEXITCODE -ne 0) { throw "pnpm install failed (exit code $LASTEXITCODE)" }
    # The plain release program, no installer: the same one the installer carries.
    & pnpm tauri build --no-bundle
    $code = $LASTEXITCODE
    $ErrorActionPreference = "Stop"
    if ($code -ne 0) { throw "the build failed (exit code $code)" }
  }
  finally { Pop-Location }
}
if (-not (Test-Path -LiteralPath $exe)) { throw "no program at $exe" }

# --- the folder that is zipped -------------------------------------------------------------------------------------------------
$work = Join-Path $Out "stage"
$folder = Join-Path $work "Snipmunk"
if (Test-Path -LiteralPath $work) { Remove-Item -LiteralPath $work -Recurse -Force -Confirm:$false }
New-Item -ItemType Directory -Force $folder | Out-Null
Copy-Item -LiteralPath $exe -Destination (Join-Path $folder "Snipmunk.exe")
# The marker: an empty file called `portable` (no extension).
[System.IO.File]::WriteAllBytes((Join-Path $folder "portable"), [byte[]]@())
Copy-Item -LiteralPath (Join-Path $repo "LICENSE") -Destination (Join-Path $folder "LICENSE")
$readme = @(
  "1. Unzip this Snipmunk folder where you can write, such as Documents or a USB stick (not Program Files).",
  "2. Run Snipmunk.exe. It needs Microsoft WebView2 (part of Windows 11; on Windows 10 install it from Microsoft first).",
  "3. All your data stays in the data folder next to Snipmunk.exe; delete the Snipmunk folder to remove everything."
)
[System.IO.File]::WriteAllText((Join-Path $folder "README.txt"), (($readme -join "`r`n") + "`r`n"), (New-Object System.Text.UTF8Encoding($false)))

# --- the zip -------------------------------------------------------------------------------------------------------------------
$zip = Join-Path $Out "Snipmunk_${version}_portable.zip"
if (Test-Path -LiteralPath $zip) { Remove-Item -LiteralPath $zip -Force -Confirm:$false }
Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem
# (the folder itself is in the zip, so unzipping makes one Snipmunk folder; the entry names use "/" as the zip format says:
# Windows PowerShell's own zip commands write "\", which other unzip programs do not like)
$archive = [System.IO.Compression.ZipFile]::Open($zip, [System.IO.Compression.ZipArchiveMode]::Create)
try {
  foreach ($file in Get-ChildItem -LiteralPath $folder -File) {
    [void][System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile($archive, $file.FullName, "Snipmunk/$($file.Name)", [System.IO.Compression.CompressionLevel]::Optimal)
  }
}
finally { $archive.Dispose() }
Remove-Item -LiteralPath $work -Recurse -Force -Confirm:$false

Write-Host ""
Write-Host "The zip holds:"
$archive = [System.IO.Compression.ZipFile]::OpenRead($zip)
try { $archive.Entries | ForEach-Object { Write-Host ("  {0}  ({1:N0} bytes)" -f $_.FullName, $_.Length) } }
finally { $archive.Dispose() }
Write-Host ""
Write-Host "PORTABLE OK: $zip"
