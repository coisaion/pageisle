$ErrorActionPreference = "Stop"
$secure = Read-Host "GitHub Token" -AsSecureString
$pointer = [Runtime.InteropServices.Marshal]::SecureStringToBSTR($secure)
try {
    $token = [Runtime.InteropServices.Marshal]::PtrToStringBSTR($pointer).Trim()
    if (-not $token) {
        throw "Token is empty."
    }
    $path = Join-Path (Split-Path -Parent $PSScriptRoot) ".github-token"
    [IO.File]::WriteAllText($path, $token, [Text.UTF8Encoding]::new($false))
    Write-Host "Token saved locally. Delete .github-token after the push."
}
finally {
    [Runtime.InteropServices.Marshal]::ZeroFreeBSTR($pointer)
}
