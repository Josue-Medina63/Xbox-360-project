# PowerShell script to fix corrupted CPU file
$content = Get-Content "src/cpu/mod.rs" -Raw

# Fix the corrupted section by replacing the broken pattern
$broken_pattern = '0x1A6 => \{ // mfctr\[\\s\\S\]*?\},\\s*                    0x1A7 => \{ // mr \(move register\) - CRITICAL for all PowerPC programs[\s\S]*?},0x1E6'
$fixed_section = @"
                    0x1A6 => { // mfctr
                        let rd = ((instruction >> 21) & 0x1F) as u8;
                        DecodedInstruction {
                            opcode,
                            instruction_type: InstructionType::Mfctr,
                            rd,
                            ra: 0,
                            rb: 0,
                            rs: 0,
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
                    0x1E6 => { // mflr
"@

$content = $content -replace $broken_pattern, $fixed_section

Set-Content "src/cpu/mod.rs" $content
Write-Host "Fixed corrupted CPU file" 