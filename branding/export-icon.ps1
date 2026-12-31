# Optional artwork export only. Building either EXE needs no Node installation.
$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath (Join-Path $PSScriptRoot '..')
try {
    if (!(Test-Path -LiteralPath 'target\icons\node_modules\sharp')) {
        & npm install --prefix .\target\icons --no-save --no-package-lock --no-fund --no-audit sharp@0.34.5
        if ($LASTEXITCODE -ne 0) { throw 'Could not install the local image exporter.' }
    }
    & node .\branding\export-icon.mjs
    if ($LASTEXITCODE -ne 0) { throw 'Could not export Windows resources.' }
} finally {
    Pop-Location
}
