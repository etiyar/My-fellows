# Creates the private Android signing key on the owner's own Windows computer. Nothing is uploaded.
# Run:  powershell -ExecutionPolicy Bypass -File make-signing-key.ps1
# Keep the .p12 file and the password in a password manager. Losing them means the app cannot be updated in place.
param(
    # Not the Desktop: that folder is often synced to OneDrive.
    [string]$OutDir = (Join-Path $env:USERPROFILE 'MyFellows-signing-key'),
    # For the automated check only. Leave empty to be asked.
    [string]$TestPassword = ''
)
$ErrorActionPreference = 'Stop'
$p12 = Join-Path $OutDir 'myfellows-android.p12'
if (Test-Path $p12) { throw "A key already exists: $p12. Nothing was changed." }

if ($TestPassword) {
    $password = ConvertTo-SecureString $TestPassword -AsPlainText -Force
} else {
    $password = Read-Host 'New password for the key (at least 16 letters and digits)' -AsSecureString
    $again = Read-Host 'Type it again' -AsSecureString
    $a = [System.Net.NetworkCredential]::new('', $password).Password
    $b = [System.Net.NetworkCredential]::new('', $again).Password
    if ($a -cne $b) { throw 'The two passwords differ. Run the script again.' }
    if ($a -notmatch '^[A-Za-z0-9]{16,}$') { throw 'Use at least 16 characters, English letters and digits only.' }
}

New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$cert = New-SelfSignedCertificate -Type Custom -Subject 'CN=My Fellows' -KeyAlgorithm RSA -KeyLength 4096 `
    -HashAlgorithm SHA256 -KeyExportPolicy Exportable -KeyUsage DigitalSignature `
    -CertStoreLocation Cert:\CurrentUser\My -NotAfter (Get-Date).AddYears(40)
try {
    Export-PfxCertificate -Cert $cert -FilePath $p12 -Password $password -ChainOption EndEntityCertOnly | Out-Null
    $hash = [System.Security.Cryptography.SHA256]::Create().ComputeHash($cert.RawData)
    $fingerprint = -join ($hash | ForEach-Object { $_.ToString('x2') })
} finally {
    Remove-Item "Cert:\CurrentUser\My\$($cert.Thumbprint)" -DeleteKey
}
[Convert]::ToBase64String([IO.File]::ReadAllBytes($p12)) | Set-Content -Path (Join-Path $OutDir 'keystore-base64.txt') -NoNewline -Encoding ascii

Write-Host ''
Write-Host "Key folder: $OutDir"
Write-Host 'GitHub > Settings > Secrets and variables > Actions > New repository secret:'
Write-Host '  ANDROID_KEYSTORE_BASE64    = the content of keystore-base64.txt'
Write-Host '  ANDROID_KEYSTORE_PASSWORD  = your password'
Write-Host "Certificate fingerprint (public, safe to share): $fingerprint"
Write-Host 'Then save the .p12 file and the password in your password manager and delete this folder.'
