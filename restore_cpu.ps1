# PowerShell script to restore corrupted CPU file
Write-Host "Restoring corrupted CPU file..."

# Remove the corrupted lines and restore proper structure
$content = Get-Content "src/cpu/mod.rs" -Raw

# Remove all corrupted regex patterns
$content = $content -replace '0x1A6 => \\{ // mfctr\[\\s\\S\]*?\},\s*                    0x1A7 => \{ // mr \(move register\) - CRI.*?},0x1E6', '0x1A6 => { // mfctr'

# Remove duplicate entries
$content = $content -replace '0x1A8 => \{ // mcrf[\s\S]*?0x1A9 => \{ // isel[\s\S]*?},', ''

# Fix the structure
$content = $content -replace '},0x1E6 => \{ // mflr', '},' + "`n                    0x1E6 => { // mflr"

Set-Content "src/cpu/mod.rs" $content
Write-Host "CPU file restored" 