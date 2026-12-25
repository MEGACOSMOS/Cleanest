# Signs executables and timestamps them, so that the signature outlives the certificate.
#   scripts\sign.ps1 -Create         makes the self-signed certificate if there is none
#   scripts\sign.ps1 a.exe, b.exe    signs these files
#
# A self-signed certificate shows that every release comes from the same author and that nobody
# changed the file since, but Windows does not trust it, so it still warns about a new download.
# With one from a certificate authority, give its thumbprint in -Thumbprint or CLEANEST_CERTIFICATE.
param([string[]]$Files, [switch]$Create, [string]$Thumbprint = $env:CLEANEST_CERTIFICATE)
$ErrorActionPreference = 'Stop'
$name = 'CN=MEGACOSMOS'

function Get-Certificate {
    Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert | Where-Object {
        $_.HasPrivateKey -and $_.NotAfter -gt (Get-Date) -and
        $(if ($Thumbprint) { $_.Thumbprint -eq $Thumbprint } else { $_.Subject -eq $name })
    } | Sort-Object NotAfter | Select-Object -Last 1
}

$certificate = Get-Certificate
if (-not $certificate -and $Create -and -not $Thumbprint) {
    # Its private key cannot be exported, so it never leaves this Windows account.
    New-SelfSignedCertificate -Type CodeSigningCert -Subject $name -FriendlyName 'Cleanest releases' `
        -KeyAlgorithm RSA -KeyLength 3072 -HashAlgorithm SHA256 -KeyExportPolicy NonExportable `
        -CertStoreLocation Cert:\CurrentUser\My -NotAfter (Get-Date).AddYears(5) | Out-Null
    $certificate = Get-Certificate
}
if (-not $certificate) { throw 'No code signing certificate. Run scripts\sign.ps1 -Create first.' }
"Certificate $($certificate.Subject) $($certificate.Thumbprint), until $($certificate.NotAfter.ToString('yyyy-MM-dd'))"

foreach ($file in $Files) {
    Set-AuthenticodeSignature $file $certificate -HashAlgorithm SHA256 -TimestampServer 'http://timestamp.digicert.com' | Out-Null
    $signature = Get-AuthenticodeSignature $file
    # The status of a self-signed file is never Valid, so check the parts.
    if ($signature.SignerCertificate.Thumbprint -ne $certificate.Thumbprint) { throw "$file was not signed" }
    if ($signature.Status -in 'HashMismatch', 'NotSigned') { throw "${file}: $($signature.StatusMessage)" }
    if (-not $signature.TimeStamperCertificate) { throw "$file has no timestamp" }
    "Signed $(Split-Path $file -Leaf)"
}
