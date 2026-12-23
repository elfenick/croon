# Publica en GitHub la versión de Cargo.toml: crea el instalador, lo firma y sube los dos archivos.
# Los Croon instalados la ofrecen en cuanto está publicada.
#   powershell -ExecutionPolicy Bypass -File scripts\publicar.ps1 -Notas notas.md [-Borrador]
param([Parameter(Mandatory)][string]$Notas, [switch]$Borrador)
$ErrorActionPreference = 'Stop'
$raiz = Split-Path -Parent $PSScriptRoot
$Notas = (Resolve-Path -LiteralPath $Notas).Path
Push-Location $raiz
try {
    if (git status --porcelain) { throw 'Hay cambios sin guardar en git.' }
    $repo = [regex]::Match((Get-Content crates\croon-app\src\update.rs -Raw), 'const REPO: &str = "([^"]*)"').Groups[1].Value
    if (-not $repo) { throw 'update.rs no dice en qué repositorio se publica.' }
    $version = [regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^version = "([\d.]+)"').Groups[1].Value
    git fetch --quiet origin
    if ((git rev-parse HEAD) -ne (git rev-parse origin/main)) { throw 'Falta subir los cambios a GitHub.' }
    & (Join-Path $PSScriptRoot 'empaquetar.ps1')
    $instalador = Join-Path $raiz "dist\Croon-$version-instalador.exe"
    & (Join-Path $PSScriptRoot 'firmar.ps1') -Instalador $instalador -Version $version
    $opciones = @('release', 'create', "v$version", $instalador, (Join-Path $raiz 'dist\actualizacion.json'),
        '--repo', $repo, '--target', (git rev-parse HEAD), '--title', "Croon $version", '--notes-file', $Notas)
    if ($Borrador) { $opciones += '--draft' }
    gh @opciones
    if ($LASTEXITCODE) { throw 'GitHub no aceptó la versión.' }
}
finally { Pop-Location }
