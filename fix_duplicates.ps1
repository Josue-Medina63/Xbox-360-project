# PowerShell script to fix duplicate opcode handlers
$content = Get-Content "src/cpu/mod.rs" -Raw

# Remove duplicate mfxer handlers
$content = $content -replace "0x1F6 => \{ // mfxer[\s\S]*?\},\s*", ""

# Remove duplicate cmpwi handler
$content = $content -replace "0x0B => \{ // cmpwi[\s\S]*?\},\s*", ""

# Remove duplicate cmpi handler  
$content = $content -replace "0x0A => \{ // cmpi[\s\S]*?\},\s*", ""

Set-Content "src/cpu/mod.rs" $content
Write-Host "Fixed duplicate opcode handlers" 