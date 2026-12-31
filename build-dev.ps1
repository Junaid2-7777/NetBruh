# Build local Windows binaries. No installer, launch, signing, publishing or tests.
[CmdletBinding()]
param([switch] $Offline)

$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath $PSScriptRoot
try {
    $arguments = @('build', '--locked', '--profile', 'compact', '--bins')
    if ($Offline) { $arguments += '--offline' }
    & cargo @arguments
    if ($LASTEXITCODE -ne 0) { throw "Cargo build failed with exit code $LASTEXITCODE" }

    $outputDirectory = Join-Path $PSScriptRoot 'dist'
    $null = New-Item -ItemType Directory -Path $outputDirectory -Force
    $target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
    foreach ($name in @('NetBruh-Preview.exe', 'NetBruh.exe')) {
        $source = Join-Path $target "compact\$name"
        $destination = Join-Path $outputDirectory $name
        Copy-Item -LiteralPath $source -Destination $destination -Force
        $bytes = (Get-Item -LiteralPath $destination).Length
        Write-Output ('{0}  {1:N1} KiB' -f $destination, ($bytes / 1KB))
    }
} finally {
    Pop-Location
}
