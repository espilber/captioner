# Firma ejecutables e instaladores de Windows con signtool.
# Uso:
#   $env:WINDOWS_SIGNING_CERT = "C:\ruta\certificado.pfx"
#   $env:WINDOWS_SIGNING_PASSWORD = "…"
#   .\scripts\sign-windows.ps1 <archivo1> [archivo2 …]
param(
  [Parameter(Mandatory = $true, ValueFromRemainingArguments = $true)]
  [string[]]$Files,
  [string]$Certificate = $env:WINDOWS_SIGNING_CERT,
  [string]$Password = $env:WINDOWS_SIGNING_PASSWORD,
  [string]$Timestamp = "http://timestamp.digicert.com"
)

if (-not $Certificate) { throw "Define WINDOWS_SIGNING_CERT o pasa -Certificate" }
if (-not (Test-Path $Certificate)) { throw "No existe el certificado: $Certificate" }

foreach ($file in $Files) {
  if (-not (Test-Path $file)) { throw "No existe: $file" }
  Write-Host "Firmando $file"
  & signtool sign /fd SHA256 /td SHA256 /tr $Timestamp /f $Certificate /p $Password $file
  if ($LASTEXITCODE -ne 0) { throw "signtool sign falló en $file" }
  & signtool verify /pa /v $file
  if ($LASTEXITCODE -ne 0) { throw "signtool verify falló en $file" }
}