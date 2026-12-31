# Build local Windows binaries. No installer, launch, signing, publishing or tests.
[CmdletBinding()]
param(
    [switch] $Offline,
    [ValidateNotNullOrEmpty()]
    [string] $OutputDirectory = 'dist'
)

$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath $PSScriptRoot
try {
    $arguments = @('build', '--locked', '--profile', 'compact', '--bins')
    if ($Offline) { $arguments += '--offline' }
    & cargo @arguments
    if ($LASTEXITCODE -ne 0) { throw "Cargo build failed with exit code $LASTEXITCODE" }

    $output = New-Item -ItemType Directory -Path $OutputDirectory -Force
    $target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
    $names = @('NetBruh-Preview.exe', 'NetBruh.exe')
    $destinations = foreach ($name in $names) { Join-Path $output.FullName $name }

    # Check both destinations before copying either half of the build.
    $running = Get-Process -Name NetBruh,NetBruh-Preview -ErrorAction SilentlyContinue
    foreach ($app in $running) {
        if ($app.Path -in $destinations) {
            throw "$($app.Path) is running. Use -OutputDirectory with a different folder to build alongside it."
        }
    }
    foreach ($name in $names) {
        $source = Join-Path $target "compact\$name"
        $destination = Join-Path $output.FullName $name
        Copy-Item -LiteralPath $source -Destination $destination -Force
        $bytes = (Get-Item -LiteralPath $destination).Length
        Write-Output ('{0}  {1:N1} KiB' -f $destination, ($bytes / 1KB))
    }
} finally {
    Pop-Location
}
