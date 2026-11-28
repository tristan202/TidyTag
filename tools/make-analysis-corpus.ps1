<#
  What TidyTag 1.2's ReplayGain and BPM/key analysis make of the corpus, for TidyTag 2's
  analysis cross-check (core\tests\golden_analysis.rs). 1.2's bin\analysisdump.exe measures
  every file in %TEMP%\tidytag-corpus\files (made by make-corpus.ps1) and writes one line per
  file plus the album values over all of them to analysis.jsonl.
    powershell -File tools\make-analysis-corpus.ps1
#>
param([string]$Corpus = (Join-Path $env:TEMP 'tidytag-corpus'))
$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$dump = Join-Path $repo 'bin\analysisdump.exe'
if (-not (Test-Path $dump)) { throw "Missing $dump - build the Pascal tools first" }
$full = [IO.Path]::GetFullPath($Corpus)
$out = Join-Path $full 'analysis.jsonl'
[Console]::OutputEncoding = New-Object Text.UTF8Encoding $false
$files = @(Get-ChildItem (Join-Path $full 'files') -File | Sort-Object Name | ForEach-Object { $_.FullName })
$lines = @(& $dump @files)
[IO.File]::WriteAllLines($out, [string[]]$lines, (New-Object Text.UTF8Encoding $false))
"$($lines.Count) lines -> $out"
