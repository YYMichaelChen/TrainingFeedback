#requires -Version 7.0
<#
.SYNOPSIS
Build TrainingFeedback Desktop for Windows; -Installer requests a separate NSIS candidate.
#>
[CmdletBinding()]
param([switch]$Installer)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$script = if ($Installer) { 'desktop:installer' } else { 'desktop:build' }
Push-Location $root
try {
    & npm.cmd --prefix web run $script -- --ci -- --locked
    if ($LASTEXITCODE -ne 0) { throw "桌面构建失败，退出码 $LASTEXITCODE" }
} finally {
    Pop-Location
}
