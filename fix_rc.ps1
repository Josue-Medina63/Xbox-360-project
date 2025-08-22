# PowerShell script to fix rc: false issues
$content = Get-Content "src/cpu/mod.rs" -Raw
$content = $content -replace "rc: false", "rc: 0"
Set-Content "src/cpu/mod.rs" $content
Write-Host "Fixed rc: false issues" 