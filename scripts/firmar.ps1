# Firma un instalador y escribe dist\actualizacion.json, que Croon comprueba antes de instalar nada.
#   scripts\firmar.ps1 -Crear              crea la clave, una sola vez
#   scripts\firmar.ps1 -Instalador ruta -Version 0.3.0
# La clave privada vive fuera del repositorio. Quien la tenga puede publicar actualizaciones que
# Croon acepta; si se pierde, los Croon ya instalados no aceptarán ninguna más.
param([switch]$Crear, [string]$Instalador, [string]$Version, [string]$Salida,
  [string]$Clave = (Join-Path $env:USERPROFILE 'Croon-firma\clave-privada.txt'))
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Core
function Hexa($bytes) { ([BitConverter]::ToString($bytes) -replace '-').ToLowerInvariant() }

if ($Crear) {
  if (Test-Path -LiteralPath $Clave) { throw "Ya hay una clave en $Clave. No se sustituye." }
  $p = New-Object Security.Cryptography.CngKeyCreationParameters
  $p.ExportPolicy = [Security.Cryptography.CngExportPolicies]::AllowPlaintextExport
  $k = [Security.Cryptography.CngKey]::Create([Security.Cryptography.CngAlgorithm]::ECDsaP256, $null, $p)
  New-Item -ItemType Directory -Force (Split-Path $Clave) | Out-Null
  [IO.File]::WriteAllText($Clave, [Convert]::ToBase64String($k.Export([Security.Cryptography.CngKeyBlobFormat]::EccPrivateBlob)))
}
if (-not (Test-Path -LiteralPath $Clave)) { throw "Falta la clave privada: $Clave" }
$blob = [Convert]::FromBase64String([IO.File]::ReadAllText($Clave).Trim())
$k = [Security.Cryptography.CngKey]::Import($blob, [Security.Cryptography.CngKeyBlobFormat]::EccPrivateBlob)
if ($Crear) {
  $publica = $k.Export([Security.Cryptography.CngKeyBlobFormat]::EccPublicBlob)
  "Publica: $(Hexa ($publica[8..71]))"
  return
}
if ($Version -notmatch '^\d+\.\d+\.\d+$') { throw 'La versión son tres números, como 0.3.0.' }
$tamano = (Get-Item -LiteralPath $Instalador).Length
$suma = (Get-FileHash -LiteralPath $Instalador -Algorithm SHA256).Hash.ToLowerInvariant()
$ecdsa = New-Object Security.Cryptography.ECDsaCng $k
$ecdsa.HashAlgorithm = [Security.Cryptography.CngAlgorithm]::Sha256
$firma = Hexa $ecdsa.SignData([Text.Encoding]::UTF8.GetBytes("croon`n$Version`n$tamano`n$suma`n"))
if (-not $Salida) { $Salida = Join-Path (Split-Path $Instalador) 'actualizacion.json' }
[IO.File]::WriteAllText($Salida, ('{{"version":"{0}","size":{1},"sha256":"{2}","signature":"{3}"}}' -f $Version, $tamano, $suma, $firma))
"Firmado: $Salida"
