# Checks that a file SignPath returned carries an Authenticode signature.
#
# Under `release-signing` the signature must also be valid on this machine
# (trusted chain, intact file). SignPath's test certificate is not trusted by
# Windows, so under any other policy a present signature is enough.

param(
    [Parameter(Mandatory = $true)][string]$Path,
    [Parameter(Mandatory = $true)][string]$Policy
)

$ErrorActionPreference = "Stop"

if (-not (Test-Path $Path)) {
    Write-Error "File to check not found: $Path"
    exit 1
}

$Signature = Get-AuthenticodeSignature -FilePath $Path
if (-not $Signature.SignerCertificate) {
    Write-Error "$Path has no Authenticode signature (status: $($Signature.Status))"
    exit 1
}

Write-Host "File:   $Path"
Write-Host "Signer: $($Signature.SignerCertificate.Subject)"
Write-Host "Status: $($Signature.Status) ($($Signature.StatusMessage))"

if ($Policy -eq "release-signing" -and $Signature.Status -ne "Valid") {
    Write-Error "$Path is not validly signed under release-signing (status: $($Signature.Status))"
    exit 1
}
