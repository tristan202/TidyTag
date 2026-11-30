# Creates the key that signs TidyTag's updates. Run it yourself, once:
#   powershell -ExecutionPolicy Bypass -File tools\make-update-key.ps1
# It asks for a password, writes %USERPROFILE%\.tidytag\updater.key (secret: back it up, never in
# the repository) and puts the public half in src-tauri\tauri.conf.json - commit that. Installed
# copies only accept updates signed with this key: without it (or its password) none can be sent.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
Set-Location $root
$dir = "$env:USERPROFILE\.tidytag"
$key = "$dir\updater.key"
if (Test-Path $key) { throw "$key exists already. Nothing changed (an existing key is never replaced)." }
New-Item -ItemType Directory -Force $dir | Out-Null
& npx tauri signer generate -w $key # asks for the password
if ($LASTEXITCODE -ne 0) { throw 'tauri signer generate failed' }
$pub = (Get-Content "$key.pub" -Raw).Trim()
$conf = "$root\src-tauri\tauri.conf.json"
$text = [IO.File]::ReadAllText($conf) -replace '"pubkey": "[^"]*"', ('"pubkey": "' + $pub + '"')
[IO.File]::WriteAllText($conf, $text) # UTF-8 without BOM
Write-Host "Done. Back up $key and its password; commit src-tauri\tauri.conf.json."
