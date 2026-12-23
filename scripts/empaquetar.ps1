# Compila Croon y crea el instalador por usuario en dist\.
# Uso: powershell -ExecutionPolicy Bypass -File scripts\empaquetar.ps1
param([switch]$SinPruebas)
$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$raiz = Split-Path -Parent $PSScriptRoot
$herramientas = Join-Path $raiz 'target\herramientas'
$makensis = Join-Path $herramientas 'nsis-3.11\makensis.exe'

# NSIS portátil de su página oficial, comprobado con SHA-256. No se instala en el sistema.
$nsisUrl = 'https://downloads.sourceforge.net/project/nsis/NSIS%203/3.11/nsis-3.11.zip'
$nsisSha = 'c7d27f780ddb6cffb4730138cd1591e841f4b7edb155856901cdf5f214394fa1'

$cargo = (Get-Command cargo -ErrorAction SilentlyContinue).Source
if (-not $cargo) { $cargo = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe' }
if (-not (Test-Path $cargo)) { throw 'No se encuentra cargo. Instala Rust desde https://rustup.rs' }
# rustup usa la versión de rust-toolchain.toml; esto cubre un RUSTUP_TOOLCHAIN distinto o un Rust sin rustup.
$fijada = [regex]::Match((Get-Content (Join-Path $raiz 'rust-toolchain.toml') -Raw), 'channel = "([\d.]+)"').Groups[1].Value

Push-Location $raiz
try {
    $actual = & (Join-Path (Split-Path $cargo) 'rustc.exe') --version
    if ($actual -notmatch ('^rustc ' + [regex]::Escape($fijada) + ' ')) { throw "Hace falta Rust $fijada y hay: $actual" }
    if (-not $SinPruebas) {
        & $cargo test --workspace --locked
        if ($LASTEXITCODE) { throw 'Fallaron las pruebas.' }
    }
    # Sin esto el ejecutable llevaría dentro las rutas de este equipo, con el nombre del usuario.
    $antes = $env:CARGO_ENCODED_RUSTFLAGS
    $env:CARGO_ENCODED_RUSTFLAGS = @("--remap-path-prefix=$env:USERPROFILE=~", "--remap-path-prefix=$raiz=croon") -join [char]0x1f
    try { & $cargo build --release --locked -p croon-app } finally { $env:CARGO_ENCODED_RUSTFLAGS = $antes }
    if ($LASTEXITCODE) { throw 'Falló la compilación.' }
    $bytes = [IO.File]::ReadAllBytes((Join-Path $raiz 'target\release\croon.exe'))
    foreach ($codigo in [Text.Encoding]::GetEncoding(28591), [Text.Encoding]::Unicode) {
        foreach ($texto in $env:USERNAME, (Split-Path -Leaf $env:USERPROFILE)) {
            if ($codigo.GetString($bytes).IndexOf($texto, [StringComparison]::OrdinalIgnoreCase) -ge 0) { throw 'El ejecutable contiene el nombre del usuario de este equipo.' }
        }
    }

    if (-not (Test-Path $makensis)) {
        New-Item -ItemType Directory -Force $herramientas | Out-Null
        $zip = Join-Path $herramientas 'nsis-3.11.zip'
        # SourceForge muestra una página web a los navegadores; con este nombre entrega el archivo.
        Invoke-WebRequest $nsisUrl -OutFile $zip -UseBasicParsing -UserAgent 'croon/0.2'
        if ((Get-FileHash $zip -Algorithm SHA256).Hash -ne $nsisSha) {
            Remove-Item $zip
            throw 'NSIS no coincide con la suma esperada; no se usa.'
        }
        Expand-Archive $zip $herramientas -Force
    }

    $avisos = Join-Path $raiz 'target\AVISOS-DE-TERCEROS.txt'
    & (Join-Path $PSScriptRoot 'avisos.ps1') -Salida $avisos -Cargo $cargo -Nsis (Split-Path $makensis)

    $version = [regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^version = "([\d.]+)"').Groups[1].Value
    $dist = Join-Path $raiz 'dist'
    New-Item -ItemType Directory -Force $dist | Out-Null
    $salida = Join-Path $dist "Croon-$version-instalador.exe"
    & $makensis /V2 /WX /INPUTCHARSET UTF8 "/DVERSION=$version" "/DRAIZ=$raiz" "/DSALIDA=$salida" packaging\instalador.nsi
    if ($LASTEXITCODE) { throw 'Falló la creación del instalador.' }
    Get-FileHash $salida -Algorithm SHA256 | Format-List Path, Hash
}
finally { Pop-Location }
