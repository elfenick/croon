# Reúne las licencias de todo lo que va dentro del instalador en un solo archivo.
# Uso: powershell -ExecutionPolicy Bypass -File scripts\avisos.ps1 -Salida archivo -Cargo cargo.exe -Nsis carpeta
param([Parameter(Mandatory)][string]$Salida, [Parameter(Mandatory)][string]$Cargo, [Parameter(Mandatory)][string]$Nsis)
$ErrorActionPreference = 'Stop'
$raiz = Split-Path -Parent $PSScriptRoot
$utf8 = New-Object System.Text.UTF8Encoding($false)
function Leer($ruta) { ([IO.File]::ReadAllText($ruta, $utf8) -replace "\r\n?", "`n").Trim() }

Push-Location $raiz
try {
    [Console]::OutputEncoding = $utf8
    $datos = (& $Cargo metadata --format-version 1 --locked --filter-platform x86_64-pc-windows-msvc) -join '' | ConvertFrom-Json
    if ($LASTEXITCODE) { throw 'Falló cargo metadata.' }
    $sysroot = (& (Join-Path (Split-Path $Cargo) 'rustc.exe') --print sysroot).Trim()
}
finally { Pop-Location }

# Lo que se enlaza en croon.exe: dependencias normales, sin las de compilación ni las de prueba.
$paquetes = @{}; $datos.packages | ForEach-Object { $paquetes[$_.id] = $_ }
$nodos = @{}; $datos.resolve.nodes | ForEach-Object { $nodos[$_.id] = $_ }
$vistos = @{}
$cola = New-Object System.Collections.Queue
$cola.Enqueue(($datos.packages | Where-Object { $_.name -eq 'croon-app' }).id)
while ($cola.Count) {
    $id = $cola.Dequeue()
    if ($vistos[$id]) { continue }
    $vistos[$id] = $true
    foreach ($d in $nodos[$id].deps) {
        if (@($d.dep_kinds | Where-Object { $null -eq $_.kind }).Count) { $cola.Enqueue($d.pkg) }
    }
}
$crates = @($vistos.Keys | ForEach-Object { $paquetes[$_] } | Where-Object { $_.source } | Sort-Object name, version)

# Cada texto se escribe una vez, con la lista de los que lo usan.
$textos = [ordered]@{}
function Anade($quien, $texto) {
    if (-not $textos.Contains($texto)) { $textos[$texto] = New-Object System.Collections.ArrayList }
    [void]$textos[$texto].Add($quien)
}
$sinTexto = @()
foreach ($c in $crates) {
    if (-not $c.license) { throw "$($c.name) no declara licencia." }
    if ($c.license -match 'GPL' -and $c.license -notmatch ' OR ') { throw "$($c.name) tiene una licencia no admitida: $($c.license)" }
    $archivos = @(Get-ChildItem -LiteralPath (Split-Path $c.manifest_path) -File | Where-Object { $_.Name -match '^(LICEN[CS]E|COPYING|COPYRIGHT|NOTICE|UNLICENSE)' })
    if ($archivos) { $archivos | ForEach-Object { Anade "$($c.name) $($c.version)" (Leer $_.FullName) } }
    else { $sinTexto += $c }
}
# Los que no incluyen el texto en su paquete: el de la licencia que declaran.
$comunes = Join-Path $raiz 'packaging\licencias'
foreach ($c in $sinTexto) {
    $puestas = 0
    foreach ($l in 'MIT', 'Apache-2.0', 'BSD-3-Clause', 'ISC', 'Zlib', 'MPL-2.0', 'Unicode-3.0') {
        if ($c.license -match ('(^|[^\w-])' + [regex]::Escape($l) + '($|[^\w.-])')) {
            $ruta = Join-Path $comunes "$l.txt"
            if (-not (Test-Path $ruta)) { throw "Falta el texto de $l para $($c.name)." }
            Anade "$($c.name) $($c.version), de $(if ($c.authors) { $c.authors -join ', ' } else { 'sus autores' })" (Leer $ruta); $puestas++
        }
    }
    if (-not $puestas) { throw "Sin texto de licencia para $($c.name): $($c.license)" }
}
Anade 'Biblioteca estándar de Rust' (Leer (Join-Path $sysroot 'share\doc\rust\licenses\MIT.txt'))
Anade 'Biblioteca estándar de Rust' (Leer (Join-Path $sysroot 'share\doc\rust\licenses\Apache-2.0.txt'))
Anade 'Mona Sans (letra de la interfaz)' (Leer (Join-Path $raiz 'web\ui\fonts\OFL.txt'))
Anade 'Oleo Script (letra del nombre)' (Leer (Join-Path $raiz 'web\ui\fonts\OleoScript-OFL.txt'))
Anade 'Cargador de Microsoft Edge WebView2 (WebView2Loader)' (Leer (Join-Path $comunes 'WebView2.txt'))
Anade 'NSIS (programa de instalación)' (Leer (Join-Path $Nsis 'COPYING'))

$raya = '=' * 78
$s = New-Object System.Text.StringBuilder
[void]$s.AppendLine("Avisos de terceros de Croon`n`nCroon incluye el software de esta lista. Cada uno conserva su licencia y sus autores.`n")
$crates | ForEach-Object { [void]$s.AppendLine("- $($_.name) $($_.version): $($_.license)$(if ($_.repository) { '. ' + $_.repository })") }
[void]$s.AppendLine('- SQLite, incluido en libsqlite3-sys: dominio público. https://sqlite.org/copyright.html')
[void]$s.AppendLine('- Biblioteca estándar de Rust: MIT OR Apache-2.0. https://www.rust-lang.org')
[void]$s.AppendLine('- Mona Sans: OFL-1.1. https://github.com/github/mona-sans')
[void]$s.AppendLine('- Oleo Script: OFL-1.1. https://github.com/google/fonts/tree/main/ofl/oleoscript')
[void]$s.AppendLine('- Cargador de Microsoft Edge WebView2: BSD-3-Clause. https://www.nuget.org/packages/Microsoft.Web.WebView2')
[void]$s.AppendLine('- NSIS: zlib/libpng. https://nsis.sourceforge.io')
foreach ($t in $textos.Keys) {
    [void]$s.AppendLine("`n$raya`n$((@($textos[$t]) | Select-Object -Unique) -join "`n")`n$raya`n`n$t")
}
New-Item -ItemType Directory -Force (Split-Path $Salida) | Out-Null
[IO.File]::WriteAllText($Salida, ($s.ToString() -replace "\r?\n", "`r`n"), (New-Object System.Text.UTF8Encoding($true)))
Write-Host "Avisos: $($crates.Count) bibliotecas, $($textos.Count) textos, $($sinTexto.Count) con el texto común."
