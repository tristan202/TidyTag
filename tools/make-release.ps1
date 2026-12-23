# Builds a TidyTag release in release\: the NSIS installer (tauri build), a portable zip and the
# Pocket Server APK (the phone app, formerly TidyTag Companion) and the TidyTag for Android APK.
# The version comes from package.json; src-tauri\Cargo.toml must match.
#   powershell -ExecutionPolicy Bypass -File tools\make-release.ps1 [-NoApk]
param(
  [switch]$NoApk  # skip the Android apps (test builds)
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
Set-Location $root

$version = (Get-Content "$root\package.json" -Raw | ConvertFrom-Json).version
if (-not $version) { throw 'No version in package.json' }
$cargo = Select-String -Path "$root\src-tauri\Cargo.toml" -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1
if (-not $cargo -or $cargo.Matches[0].Groups[1].Value -ne $version) {
  throw "src-tauri\Cargo.toml: version does not match package.json ($version)"
}
Write-Host "TidyTag $version"

$built = "$root\src-tauri\target\release\TidyTag.exe"
if (Get-Process TidyTag -ErrorAction SilentlyContinue | Where-Object Path -eq $built) {
  throw 'Close src-tauri\target\release\TidyTag.exe first (it is rebuilt).'
}

# updates: tauri build signs the installer with the key from tools\make-update-key.ps1
$updKey = "$env:USERPROFILE\.tidytag\updater.key"
if (-not (Test-Path $updKey)) { throw "No $updKey - run tools\make-update-key.ps1 once first." }
if ([IO.File]::ReadAllText("$root\src-tauri\tauri.conf.json") -match '"pubkey": ""') {
  throw 'src-tauri\tauri.conf.json has no updater pubkey (tools\make-update-key.ps1 puts it there).'
}
$env:TAURI_SIGNING_PRIVATE_KEY = (Get-Content $updKey -Raw).Trim()
if ($null -eq $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD) {
  $s = Read-Host 'Password for the update key' -AsSecureString
  $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = [Runtime.InteropServices.Marshal]::PtrToStringAuto([Runtime.InteropServices.Marshal]::SecureStringToBSTR($s))
}

Write-Host '== Release build and installer'
& npm run dist
if ($LASTEXITCODE -ne 0) { throw 'tauri build failed' }
$exe = Get-Item $built
if (-not $exe.VersionInfo.ProductVersion.StartsWith($version)) {
  throw "TidyTag.exe reports version $($exe.VersionInfo.ProductVersion)"
}

$out = "$root\release"
New-Item -ItemType Directory -Force $out | Out-Null
$setup = "$out\TidyTag-$version-setup.exe"
Copy-Item "$root\src-tauri\target\release\bundle\nsis\TidyTag_${version}_x64-setup.exe" $setup -Force

Write-Host '== latest.json (upload it with the release: installed copies look for it on the latest one)'
$sig = (Get-Content "$root\src-tauri\target\release\bundle\nsis\TidyTag_${version}_x64-setup.exe.sig" -Raw).Trim()
# the notes the update question shows: release\notes-<version>.md, when it is written before this runs
$notesFile = "$out\notes-$version.md"
$notes = if (Test-Path $notesFile) { [IO.File]::ReadAllText($notesFile).Trim() } else { '' }
$latest = [ordered]@{
  version   = $version
  notes     = $notes
  pub_date  = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
  platforms = @{ 'windows-x86_64' = @{ signature = $sig; url = "https://github.com/tristan202/TidyTag/releases/download/$version/TidyTag-$version-setup.exe" } }
}
$latestJson = "$out\latest.json"
[IO.File]::WriteAllText($latestJson, ($latest | ConvertTo-Json -Depth 4))

Write-Host '== Portable zip'
$stage = "$out\TidyTag-$version-portable"
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory $stage | Out-Null
Copy-Item $exe.FullName $stage
Copy-Item "$root\LICENSE" "$stage\LICENSE.txt"
Copy-Item "$root\README.md" $stage
$zip = "$out\TidyTag-$version-portable.zip"
if (Test-Path $zip) { Remove-Item $zip }
Compress-Archive -Path "$stage\*" -DestinationPath $zip
Remove-Item -Recurse -Force $stage

$files = @($setup, $zip, $latestJson)
if (-not $NoApk) {
  Write-Host '== Pocket Server (Android)'
  # signing key: the user's own %USERPROFILE%\.tidytag\release.properties with keystore, storePassword,
  # keyAlias, keyPassword (never in the repository); without it a debug-signed APK is made
  $props = "$env:USERPROFILE\.tidytag\release.properties"
  # in %USERPROFILE%, not %LOCALAPPDATA%: what the Claude app writes there is only visible to it
  $java = "$env:USERPROFILE\TidyTagBuildTools\jdk17"
  # the companion builds with JDK 17 (Gradle toolchain); another JAVA_HOME, e.g. JDK 21, fails
  if (-not (Test-Path "$java\bin\java.exe")) { throw "JDK 17 not found in $java" }
  $env:JAVA_HOME = $java
  $apk = "$out\PocketServer-$version.apk"
  if (Test-Path $props) {
    $p = @{}
    Get-Content $props | Where-Object { $_ -match '^\s*([^#=]+?)\s*=\s*(.*)$' } | ForEach-Object { $p[$Matches[1]] = $Matches[2] }
    & "$root\companion\gradlew.bat" -p "$root\companion" :app:assembleRelease -q --no-watch-fs "-PappVersion=$version" `
      "-PtidytagKeystore=$($p.keystore)" "-PtidytagStorePassword=$($p.storePassword)" `
      "-PtidytagKeyAlias=$($p.keyAlias)" "-PtidytagKeyPassword=$($p.keyPassword)"
    if ($LASTEXITCODE -ne 0) { throw 'Android build failed' }
    Copy-Item "$root\companion\app\build\outputs\apk\release\app-release.apk" $apk -Force
    # shortcut: apps 2.1.4 and older only look for the old name, so the same APK goes up under it too;
    # drop this once those have updated (a few releases after the rename)
    $old = "$out\TidyTag-Companion-$version.apk"
    Copy-Item $apk $old -Force
    $files += $old
    Write-Host '== TidyTag for Android'
    & "$root\tools\build-android.ps1"
    $files += "$out\TidyTag-Android-$version.apk"
  } else {
    Write-Warning "No $props - the APK is signed with this PC's debug key (fine for testing, not for publishing)"
    & "$root\companion\gradlew.bat" -p "$root\companion" :app:assembleDebug -q --no-watch-fs "-PappVersion=$version"
    if ($LASTEXITCODE -ne 0) { throw 'Android build failed' }
    $apk = "$out\PocketServer-$version-debug.apk"
    Copy-Item "$root\companion\app\build\outputs\apk\debug\app-debug.apk" $apk -Force
  }
  $files += $apk
}

Write-Host '== Files (SHA-256 for the release notes)'
foreach ($f in $files) {
  $h = (Get-FileHash $f -Algorithm SHA256).Hash.ToLower()
  '{0}  {1:N0} KB  {2}' -f (Split-Path -Leaf $f), ((Get-Item $f).Length / 1KB), $h
}
