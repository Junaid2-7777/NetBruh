# Export the selected transparent PNG as multi-resolution Windows resources.
param([string]$Source = "01-signal-fade.png")
Add-Type -AssemblyName System.Drawing
$sourceFile = Join-Path $PSScriptRoot $Source
$iconFile = Join-Path $PSScriptRoot "..\assets\NetBruh.ico"
$original = [System.Drawing.Image]::FromFile($sourceFile)
$frames = [ordered]@{}
try {
    foreach ($size in @(16, 24, 32, 48, 64, 256)) {
        $bitmap = [System.Drawing.Bitmap]::new($size,$size)
        $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
        $memory = [System.IO.MemoryStream]::new()
        try {
            $graphics.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
            $graphics.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
            $graphics.DrawImage($original, 0, 0, $size, $size)
            $bitmap.Save($memory,[System.Drawing.Imaging.ImageFormat]::Png)
            $frames.Add($size,$memory.ToArray())
        } finally {
            $memory.Dispose()
            $graphics.Dispose()
            $bitmap.Dispose()
        }
    }
} finally { $original.Dispose() }
$writer = [System.IO.BinaryWriter]::new([System.IO.File]::Create($iconFile))
try {
    $writer.Write([uint16]0)
    $writer.Write([uint16]1)
    $writer.Write([uint16]$frames.Count)
    $offset = 6 + 16 * $frames.Count
    foreach ($entry in $frames.GetEnumerator()) {
        $dimension = [byte]($entry.Key % 256)
        $writer.Write([byte[]]@($dimension,$dimension,0,0))
        $writer.Write([uint16]1)
        $writer.Write([uint16]32)
        $writer.Write([int]$entry.Value.Length)
        $writer.Write([int]$offset)
        $offset += $entry.Value.Length
    }
    foreach ($frame in $frames.Values) { $writer.Write([byte[]]$frame) }
} finally { $writer.Dispose() }
