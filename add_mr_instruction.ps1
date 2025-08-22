# PowerShell script to add mr instruction
$content = Get-Content "src/cpu/mod.rs" -Raw

# Add mr instruction after mfctr in the 0x1F opcode section
$mr_instruction = @"
                    0x1A7 => { // mr (move register) - CRITICAL for all PowerPC programs
                        let rd = ((instruction >> 21) & 0x1F) as u8;
                        let rs = ((instruction >> 16) & 0x1F) as u8;
                        DecodedInstruction {
                            opcode,
                            instruction_type: InstructionType::Mr,
                            rd,
                            ra: 0,
                            rb: 0,
                            rs,
                            immediate: 0,
                            immediate_unsigned: 0,
                            bo: 0,
                            bi: 0,
                            bd: 0,
                            aa: false,
                            lk: false,
                            oe: false,
                            rc: 0,
                        }
                    },
"@

# Find the mfctr instruction and add mr after it
$pattern = '0x1A6 => \{ // mfctr[\s\S]*?\},\s*'
$replacement = $pattern + $mr_instruction

$content = $content -replace $pattern, $replacement

Set-Content "src/cpu/mod.rs" $content
Write-Host "Added mr instruction to CPU decoder" 