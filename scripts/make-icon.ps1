# Draws the application icon: assets\cleanest.ico, assets\cleanest.png and, for the title bar,
# assets\cleanest-small.png.
Add-Type -AssemblyName System.Drawing
$assets = Join-Path $PSScriptRoot '..\assets'

# `$shown` is the size it will be seen at, when that is not its own.
function New-Icon([int]$size, [int]$shown = $size) {
    $bitmap = New-Object Drawing.Bitmap $size, $size
    $g = [Drawing.Graphics]::FromImage($bitmap)
    $g.SmoothingMode = 'AntiAlias'
    $g.PixelOffsetMode = 'HighQuality'
    $g.ScaleTransform($size / 256, $size / 256)
    # A white eye over a white smile, with nothing behind them. The thin contour keeps them visible
    # on a white background. Small sizes need heavier shapes to stay legible.
    $eye, $stroke, $contour = if ($shown -le 24) { 84, 38, 14 } elseif ($shown -le 48) { 80, 34, 10 } else { 76, 30, 7 }
    $grey = [Drawing.Color]::FromArgb(255, 95, 98, 102)
    foreach ($layer in @(@($grey, $contour), @([Drawing.Color]::White, 0))) {
        $color, $extra = $layer
        $brush = New-Object Drawing.SolidBrush $color
        $wide = $eye + 2 * $extra
        $g.FillEllipse($brush, 128 - $wide / 2, 68 - $wide / 2, $wide, $wide)
        $pen = New-Object Drawing.Pen $color, ($stroke + 2 * $extra)
        $pen.StartCap = 'Round'; $pen.EndCap = 'Round'
        $g.DrawArc($pen, 32, 20, 192, 192, 22, 136)
    }
    $g.Dispose()
    $stream = New-Object IO.MemoryStream
    $bitmap.Save($stream, [Drawing.Imaging.ImageFormat]::Png)
    , $stream.ToArray()
}

$sizes = 16, 20, 24, 32, 48, 64, 256
$images = @{}
foreach ($size in $sizes) { $images[$size] = New-Icon $size }
$out = New-Object IO.MemoryStream
$writer = New-Object IO.BinaryWriter $out
$writer.Write([uint16]0); $writer.Write([uint16]1); $writer.Write([uint16]$sizes.Count)
$offset = 6 + 16 * $sizes.Count
foreach ($size in $sizes) {
    $writer.Write([byte]($size % 256)); $writer.Write([byte]($size % 256))
    $writer.Write([uint16]0); $writer.Write([uint16]1); $writer.Write([uint16]32)
    $writer.Write([uint32]$images[$size].Length); $writer.Write([uint32]$offset)
    $offset += $images[$size].Length
}
foreach ($size in $sizes) { $writer.Write([byte[]]$images[$size]) }
[IO.File]::WriteAllBytes((Join-Path $assets 'cleanest.ico'), $out.ToArray())
[IO.File]::WriteAllBytes((Join-Path $assets 'cleanest.png'), $images[256])
[IO.File]::WriteAllBytes((Join-Path $assets 'cleanest-small.png'), (New-Icon 64 16))
