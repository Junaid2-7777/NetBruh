# Optional developer tool. Requires npm and FontTools (pyftsubset).
$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath (Join-Path $PSScriptRoot '..')
try {
    $package = 'target\lucide\node_modules\lucide-static'
    $version = '1.98.0'
    if (!(Test-Path -LiteralPath "$package\package.json") -or
        (Get-Content "$package\package.json" -Raw | ConvertFrom-Json).version -ne $version) {
        & npm install --prefix .\target\lucide --no-save --no-package-lock --no-fund --no-audit --ignore-scripts "lucide-static@$version"
        if ($LASTEXITCODE -ne 0) { throw 'Could not install the icon source.' }
    }
    $codes = Get-Content "$package\font\codepoints.json" -Raw | ConvertFrom-Json
    $glyphs = foreach ($line in Get-Content .\src\ui\icons.rs) {
        if ($line -match '=> \(0x([A-F0-9]{4}), 0x[A-F0-9]{4}\),\s*// ([a-z0-9-]+)$') {
            $name = $Matches[2]
            $code = $Matches[1]
            if ($codes.$name -ne [Convert]::ToInt32($code, 16)) { throw "Check Lucide icon $name" }
            "U+$code"
        }
    }
    if (!$glyphs) { throw 'Missing icon map.' }
    & pyftsubset "$package\font\lucide.ttf" "--unicodes=$($glyphs -join ',')" --no-hinting --drop-tables+=GSUB,GPOS,GDEF --no-layout-closure --no-recalc-timestamp --output-file=assets/lucide.ttf
    if ($LASTEXITCODE -ne 0) { throw 'Could not subset the icon font.' }
    Copy-Item -LiteralPath "$package\LICENSE" -Destination 'assets\lucide-license.txt' -Force
    Write-Output "Packaged $($glyphs.Count) Lucide icons."
} finally {
    Pop-Location
}
