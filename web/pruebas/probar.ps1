# Pruebas web de Croon con Edge sin ventana. Sale con 1 si algo falla.
#   powershell -NoProfile -ExecutionPolicy Bypass -File web\pruebas\probar.ps1 [-Temporal carpeta] [-Edge ruta]
param(
  [string]$Temporal = $env:TEMP,
  [string]$Edge = 'C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe',
  [switch]$Conservar
)
$ErrorActionPreference = 'Stop'
$web = Split-Path -Parent $PSScriptRoot
$dir = Join-Path $Temporal ('croon-pruebas-' + [guid]::NewGuid().ToString('N').Substring(0, 8))
$utf8 = New-Object System.Text.UTF8Encoding($false)
$fallos = 0

function Leer($ruta) { [IO.File]::ReadAllText($ruta, $utf8) }
function LeerAbierto($ruta) {
  $f = [IO.File]::Open($ruta, 'Open', 'Read', 'ReadWrite')
  try { (New-Object IO.StreamReader($f, $utf8)).ReadToEnd() } finally { $f.Dispose() }
}
function Escribir($ruta, $texto) { [IO.File]::WriteAllText($ruta, $texto, $utf8) }
function Mal($texto) { Write-Host "MAL  $texto"; $script:fallos++ }

try {
  if (-not (Test-Path -LiteralPath $Edge)) { throw "No se encuentra Edge en $Edge" }
  New-Item -ItemType Directory -Path $dir | Out-Null
  Copy-Item (Join-Path $PSScriptRoot '*') $dir
  Copy-Item (Join-Path $web 'ui') (Join-Path $dir 'ui') -Recurse
  Copy-Item (Join-Path $PSScriptRoot '*.js') (Join-Path $dir 'ui')

  # El guion real, sin cambios, con ventana, direccion y navegacion simuladas.
  $puente = Leer (Join-Path $web 'bridge\bridge.js')
  Escribir (Join-Path $dir 'puente-envuelto.js') ("window.cargaPuente = function (window, location, navigation) {" + [Environment]::NewLine + $puente + [Environment]::NewLine + "};")

  # La interfaz real, con un Rust simulado delante y las pruebas detras.
  $html = Leer (Join-Path $web 'ui\index.html')
  $marca = '<script src="app.js"></script>'
  if (-not $html.Contains($marca)) { throw 'index.html ya no carga app.js como se esperaba' }
  Escribir (Join-Path $dir 'ui\index.html') $html.Replace($marca, '<script src="interfaz-antes.js"></script>' + $marca + '<script src="comun.js"></script><script src="interfaz.js"></script>')

  # Comprobaciones sobre los archivos.
  if ($html -notmatch "default-src 'none'" -or $html -match 'unsafe-') { Mal 'la politica de contenido no es estricta' }
  foreach ($f in 'index.html', 'app.css', 'app.js', 'idiomas.js') {
    if ((Leer (Join-Path $web "ui\$f")) -match 'https?://') { Mal "$f contiene una direccion remota" }
  }
  foreach ($f in 'app.js', 'idiomas.js') {
    if ((Leer (Join-Path $web "ui\$f")) -match 'innerHTML|outerHTML|insertAdjacentHTML|document\.write|\beval\b') { Mal "$f inserta HTML" }
  }
  # Rust cambia este atributo por el del idioma guardado.
  if ([regex]::Matches($html, '<html lang="en">').Count -ne 1) { Mal 'index.html no lleva <html lang="en"> una sola vez' }
  if ($puente -match '\bfetch\b|XMLHttpRequest|sendBeacon|document\.cookie|innerHTML|\.style\b|console\.') { Mal 'bridge.js usa algo prohibido' }
  foreach ($f in 'MonaSans.woff2', 'OFL.txt') { if (-not (Test-Path (Join-Path $web "ui\fonts\$f"))) { Mal "falta fonts\$f" } }

  foreach ($pagina in 'pagina.html', 'marco.html') {
    $salida = Join-Path $dir "$pagina.txt"
    $url = ([Uri](Join-Path $dir $pagina)).AbsoluteUri
    $argumentos = @('--headless=new', '--disable-gpu', '--no-first-run', '--mute-audio', '--window-size=1600,1100',
      '--virtual-time-budget=180000', ('--user-data-dir="' + (Join-Path $dir "perfil-$pagina") + '"'), '--dump-dom', $url)
    $p = Start-Process -FilePath $Edge -ArgumentList $argumentos -PassThru -NoNewWindow -RedirectStandardOutput $salida -RedirectStandardError "$salida.err"
    # El primer proceso de Edge puede acabar antes que el que escribe: manda el final del documento.
    $limite = (Get-Date).AddSeconds(240); $texto = ''
    while ((Get-Date) -lt $limite -and $texto -notmatch '</html>\s*$') { Start-Sleep -Milliseconds 500; $texto = LeerAbierto $salida }
    if (-not $p.HasExited) { [void]$p.WaitForExit(10000) }
    if ($texto -notmatch '</html>\s*$') { Mal "$pagina no termino a tiempo"; continue }
    if ($texto -notmatch '(?s)<pre id="resultado">(.*?)</pre>') { Mal "$pagina no dio resultados"; continue }
    $lineas = [Net.WebUtility]::HtmlDecode($Matches[1]) -split "\r?\n" | Where-Object { $_ }
    Write-Host "== $pagina"
    $lineas | ForEach-Object { Write-Host $_ }
    $malas = @($lineas | Where-Object { $_ -like 'MAL*' }).Count
    $buenas = @($lineas | Where-Object { $_ -like 'BIEN*' }).Count
    $script:fallos += $malas
    if (-not ($lineas -contains "FIN $($malas + $buenas)") -or ($malas + $buenas) -eq 0) { Mal "$pagina quedo a medias" }
  }
}
catch { Mal $_.Exception.Message }
finally {
  if ($Conservar) { Write-Host "Archivos en $dir" }
  for ($i = 0; $i -lt 10 -and -not $Conservar -and (Test-Path -LiteralPath $dir); $i++) {
    try { Remove-Item -LiteralPath $dir -Recurse -Force -ErrorAction Stop } catch { Start-Sleep -Milliseconds 500 }
  }
}
if ($fallos) { Write-Host "Fallan $fallos"; exit 1 }
Write-Host 'Todo bien'
exit 0
