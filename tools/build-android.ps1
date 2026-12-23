# Builds the signed TidyTag for Android (arm64) as release\TidyTag-Android-<version>.apk.
# The version comes from package.json. Signing values are read from
# %USERPROFILE%\.tidytag\release.properties (keystore, storePassword, keyAlias, keyPassword) and
# handed to Gradle as environment variables; they are never printed or stored.
#   powershell -ExecutionPolicy Bypass -File tools\build-android.ps1
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$version = (Get-Content "$root\package.json" -Raw | ConvertFrom-Json).version

$props = "$env:USERPROFILE\.tidytag\release.properties"
if (-not (Test-Path $props)) { throw "No $props - run tools\make-key.ps1 once first." }
$p = @{}
Get-Content $props | Where-Object { $_ -match '^\s*([^#=]+?)\s*=\s*(.*)$' } | ForEach-Object { $p[$Matches[1]] = $Matches[2].TrimEnd() }
foreach ($k in 'keystore', 'storePassword', 'keyAlias', 'keyPassword') {
  if (-not $p[$k]) { throw "$props has no value for '$k'" }
}

$saved = @{}
foreach ($n in 'JAVA_HOME', 'GRADLE_OPTS') { $saved[$n] = [Environment]::GetEnvironmentVariable($n) }
Push-Location "$root\android"
try {
  $env:TIDYTAG_KEYSTORE = $p.keystore
  $env:TIDYTAG_STORE_PASSWORD = $p.storePassword
  $env:TIDYTAG_KEY_ALIAS = $p.keyAlias
  $env:TIDYTAG_KEY_PASSWORD = $p.keyPassword
  # in %USERPROFILE%, not %LOCALAPPDATA%: what the Claude app writes there is only visible to it
  if (-not $env:ANDROID_HOME) { $env:ANDROID_HOME = "$env:USERPROFILE\TidyTagBuildTools\android-sdk" }
  if (-not $env:NDK_HOME) { $env:NDK_HOME = "$env:ANDROID_HOME\ndk\27.3.13750724" }
  # this build needs JDK 21 (the Pocket Server one needs 17); another place: TIDYTAG_JDK21
  $env:JAVA_HOME = if ($env:TIDYTAG_JDK21) { $env:TIDYTAG_JDK21 } else { "$env:USERPROFILE\tools\rea\jdk-21.0.12.1+1" }
  if (-not (Test-Path "$env:JAVA_HOME\bin\java.exe")) { throw "JDK 21 not found in $env:JAVA_HOME" }
  # no Gradle daemon left behind holding the signing values
  $env:GRADLE_OPTS = "$env:GRADLE_OPTS -Dorg.gradle.daemon=false".Trim()

  # drop old release output so a stale APK can never be copied
  $apkDir = "$root\android\src-tauri\gen\android\app\build\outputs\apk"
  Get-ChildItem $apkDir -Directory -ErrorAction SilentlyContinue | ForEach-Object { Remove-Item "$($_.FullName)\release" -Recurse -Force -ErrorAction SilentlyContinue }
  & npm run tauri -- android build --apk --target aarch64
  if ($LASTEXITCODE -ne 0) { throw 'Android build failed' }
  $built = Get-ChildItem $apkDir -Recurse -Filter '*.apk' | Where-Object { $_.Directory.Name -eq 'release' -and $_.Name -notmatch 'unsigned' } | Select-Object -First 1
  if (-not $built) { throw 'No signed release APK in the Gradle output' }
  New-Item -ItemType Directory -Force "$root\release" | Out-Null
  $apk = "$root\release\TidyTag-Android-$version.apk"
  Copy-Item $built.FullName $apk -Force
  Write-Host "APK: $apk"
} finally {
  Pop-Location
  Remove-Item Env:TIDYTAG_KEYSTORE, Env:TIDYTAG_STORE_PASSWORD, Env:TIDYTAG_KEY_ALIAS, Env:TIDYTAG_KEY_PASSWORD -ErrorAction SilentlyContinue
  foreach ($n in $saved.Keys) { [Environment]::SetEnvironmentVariable($n, $saved[$n]) }
}
