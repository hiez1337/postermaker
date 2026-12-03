<#
.SYNOPSIS
    Runs PosterMaker frontend and Rust verification gates locally.
.EXAMPLE
    .\scripts\check.ps1
    .\scripts\check.ps1 -FrontendOnly
    .\scripts\check.ps1 -RustOnly
#>
[CmdletBinding()]
param(
    [switch]$FrontendOnly,
    [switch]$RustOnly
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

if ($FrontendOnly -and $RustOnly) {
    throw "Cannot specify both -FrontendOnly and -RustOnly."
}

$repoRoot = Split-Path -Parent $PSScriptRoot
$uiDir = Join-Path $repoRoot 'ui'

function Invoke-CheckStep {
    param(
        [string]$Label,
        [string]$WorkingDirectory,
        [scriptblock]$Action
    )

    Write-Host "==> $Label" -ForegroundColor Cyan
    Push-Location $WorkingDirectory
    try {
        $global:LASTEXITCODE = 0
        & $Action
        if ($LASTEXITCODE -ne 0) {
            throw "Step failed with exit code ${LASTEXITCODE}: $Label"
        }
    } finally {
        Pop-Location
    }
}

if (-not $RustOnly) {
    Invoke-CheckStep -Label 'Frontend: npm run typecheck' -WorkingDirectory $uiDir -Action { npm run typecheck }
    Invoke-CheckStep -Label 'Frontend: npm run build' -WorkingDirectory $uiDir -Action { npm run build }
}

if (-not $FrontendOnly) {
    Invoke-CheckStep -Label 'Rust: cargo fmt --all -- --check' -WorkingDirectory $repoRoot -Action { cargo fmt --all -- --check }
    Invoke-CheckStep -Label 'Rust: cargo clippy --workspace --all-targets --locked -- -D warnings' -WorkingDirectory $repoRoot -Action { cargo clippy --workspace --all-targets --locked -- -D warnings }
    Invoke-CheckStep -Label 'Rust: cargo test --workspace --locked' -WorkingDirectory $repoRoot -Action { cargo test --workspace --locked }
}

Write-Host "All requested checks passed." -ForegroundColor Green
