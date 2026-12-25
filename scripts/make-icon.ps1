# Draws the application icon and packs it as assets\cleanest.ico and assets\cleanest.png.
Add-Type -AssemblyName System.Drawing
$assets = Join-Path $PSScriptRoot '..\assets'

function New-Icon([int]$size) {
    $bitmap = New-Object Drawing.Bitmap $size, $size
    $g = [Drawing.Graphics]::FromImage($bitmap)
    $g.SmoothingMode = 'AntiAlias'
    $g.PixelOffsetMode = 'HighQuality'
    $g.ScaleTransform($size / 256, $size / 256)
    $tile = New-Object Drawing.Drawing2D.GraphicsPath
    $d = 116
    $tile.AddArc(8, 8, $d, $d, 180, 90); $tile.AddArc(248 - $d, 8, $d, $d, 270, 90)
    $tile.AddArc(248 - $d, 248 - $d, $d, $d, 0, 90); $tile.AddArc(8, 248 - $d, $d, $d, 90, 90)
    $tile.CloseFigure()
    $fill = New-Object Drawing.Drawing2D.LinearGradientBrush (
        (New-Object Drawing.PointF 0, 0), (New-Object Drawing.PointF 0, 256),
        [Drawing.Color]::FromArgb(255, 140, 143, 147), [Drawing.Color]::FromArgb(255, 88, 91, 95))
    $g.FillPath($fill, $tile)
    # An eye over a smile. Small sizes need heavier shapes to stay legible.
    $eye, $stroke = if ($size -le 24) { 64, 30 } elseif ($size -le 48) { 60, 26 } else { 56, 22 }
    $g.FillEllipse([Drawing.Brushes]::White, 128 - $eye / 2, 86 - $eye / 2, $eye, $eye)
    $pen = New-Object Drawing.Pen ([Drawing.Color]::White), $stroke
    $pen.StartCap = 'Round'; $pen.EndCap = 'Round'
    $g.DrawArc($pen, 56, 50, 144, 144, 22, 136)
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
