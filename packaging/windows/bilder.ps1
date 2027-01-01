# SaxLink für Windows: Bilder des Fensters mit Beispielstationen, um den Bau zu prüfen.
param([Parameter(Mandatory)][string]$Programm, [Parameter(Mandatory)][string]$Ziel, [string[]]$Ansichten = @('bereit', 'x', 'favoriten', 'gruppe', 'umbenennen', 'belegen', 'belegen2', 'listezu', 'zu', 'zwoelf', 'oben', 'erstes', 'ohnemenue', 'frage', 'start1', 'start2', 'start3', 'start4', 'start5', 'laender', 'klang', 'nachrichten', 'details', 'karte', 'logbuch', 'runden', 'einstellungen:0', 'einstellungen:2', 'einstellungen:4', 'einstellungen:6', 'neu', 'ort3', 'ortzu', 'besetzt', 'getrennt', 'trennen', 'cq'))
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force $Ziel | Out-Null
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
try { Set-DisplayResolution -Width 1920 -Height 1080 -Force -ErrorAction Stop; Start-Sleep 2 } catch { Write-Host "Auflösung: $($_.Exception.Message)" }
$b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$fehler = 0
foreach ($a in $Ansichten) {
    $p = Start-Process $Programm -ArgumentList $(if ($a -eq 'erststart') { '--ohne' } else { "--demo=$a" }) -PassThru
    for ($i = 0; $i -lt 60; $i++) { Start-Sleep -Milliseconds 500; $p.Refresh(); if ($p.HasExited -or $p.MainWindowHandle -ne 0) { break } }
    if ($p.HasExited -or $p.MainWindowHandle -eq 0) { Write-Host "KEIN FENSTER: $a (Code $(if ($p.HasExited) { $p.ExitCode }))"; $fehler++; if (-not $p.HasExited) { $p.Kill() }; continue }
    Start-Sleep 4
    $bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height
    $g = [System.Drawing.Graphics]::FromImage($bmp); $g.CopyFromScreen($b.Left, $b.Top, 0, 0, $bmp.Size); $g.Dispose()
    $f = Join-Path $Ziel "$($a -replace ':', '-').png"; $bmp.Save($f, [System.Drawing.Imaging.ImageFormat]::Png); $bmp.Dispose()
    $p.Refresh(); Write-Host "$f, $([math]::Round($p.WorkingSet64 / 1MB)) MB, beendet: $($p.HasExited)"
    if ($p.HasExited) { $fehler++ } else { [void]$p.CloseMainWindow(); Start-Sleep 1; if (-not $p.HasExited) { $p.Kill() } }
}
if ($fehler) { throw "$fehler Ansichten ohne Bild" }
$global:LASTEXITCODE = 0
