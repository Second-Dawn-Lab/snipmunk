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
#   -SkipBuild  packaging only: zip the release program that is already built, no build, no pnpm, no cargo. The program is
#               <Target>\release\snipmunk.exe, or the file named by -Exe
#   -Exe        the release program to zip (with -SkipBuild); the release workflow gives it the very exe the installer carries
#
# In CI (the release workflow) it runs as `scripts/build-portable.ps1 -SkipBuild -Exe target/release/snipmunk.exe -Out portable-out`.
# It never asks anything; every problem is a `throw`, so the step (and the run) fails with a clear message. When GITHUB_ENV is set
# it adds PORTABLE_ZIP=<path of the zip> for the later steps.
param(
  [string]$Target = "E:\SecondDawn\snipmunk\target-release",
  [string]$Out = "",
  [switch]$SkipBuild,
  [string]$Exe = ""
)
$ErrorActionPreference = "Stop"
$repo = Split-Path -Parent $PSScriptRoot
if (-not $Out) { $Out = Join-Path $repo "dist-portable" }

$version = (Get-Content -LiteralPath (Join-Path $repo "package.json") -Raw | ConvertFrom-Json).version
if ($version -notmatch '^\d+\.\d+\.\d+$') { throw "the version in package.json is not x.y.z: $version" }
# (PowerShell names are not case sensitive: `$program` must not be called `$exe`, that is the parameter)
if ($Exe) { $program = $Exe } else { $program = Join-Path $Target "release\snipmunk.exe" }

# --- the program ---------------------------------------------------------------------------------------------------------------
if (-not $SkipBuild) {
  if ($Target -match '^[cC]:') { throw "the build folder must not be on C: ($Target)" }
  $drive = (Split-Path -Qualifier $Target).TrimEnd(':')
  $free = [math]::Floor((Get-PSDrive $drive).Free / 1GB)
  Write-Host "Free space on ${drive}: $free GB"
  if ($free -lt 10) { throw "less than 10 GB free on ${drive}: free some space first" }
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
if (-not (Test-Path -LiteralPath $program -PathType Leaf)) { throw "no program to zip: $program is not there" }
if ((Get-Item -LiteralPath $program).Length -lt 1MB) { throw "$program is too small to be the release program" }
# (full paths: .NET's current folder is not always PowerShell's)
$program = (Resolve-Path -LiteralPath $program).Path
if (-not [System.IO.Path]::IsPathRooted($Out)) { $Out = Join-Path (Get-Location).Path $Out }
$Out = [System.IO.Path]::GetFullPath($Out)

# --- the folder that is zipped -------------------------------------------------------------------------------------------------
$work = Join-Path $Out "stage"
$folder = Join-Path $work "Snipmunk"
if (Test-Path -LiteralPath $work) { Remove-Item -LiteralPath $work -Recurse -Force -Confirm:$false }
New-Item -ItemType Directory -Force $folder | Out-Null
Copy-Item -LiteralPath $program -Destination (Join-Path $folder "Snipmunk.exe")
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
try {
  $entries = @($archive.Entries)
  $entries | ForEach-Object { Write-Host ("  {0}  ({1:N0} bytes)" -f $_.FullName, $_.Length) }
  # Read back what was written: exactly these four files, the marker empty, the program as big as the one that went in.
  $names = ($entries | ForEach-Object { $_.FullName } | Sort-Object) -join ","
  $want = (@("Snipmunk/Snipmunk.exe", "Snipmunk/portable", "Snipmunk/LICENSE", "Snipmunk/README.txt") | Sort-Object) -join ","
  if ($names -ne $want) { throw "the zip holds the wrong files: $names" }
  if (($entries | Where-Object { $_.FullName -eq "Snipmunk/portable" }).Length -ne 0) { throw "the portable marker in the zip is not empty" }
  if (($entries | Where-Object { $_.FullName -eq "Snipmunk/Snipmunk.exe" }).Length -ne (Get-Item -LiteralPath $program).Length) { throw "the program in the zip is not the one given" }
}
finally { $archive.Dispose() }
if ($env:GITHUB_ENV) { Add-Content -LiteralPath $env:GITHUB_ENV -Value "PORTABLE_ZIP=$zip" -Encoding utf8 }
Write-Host ""
Write-Host "PORTABLE OK: $zip"
