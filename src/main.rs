use std::{
    fs::File,
    io::{Error, Write},
    process::exit,
};

fn decode_func3(instr: u32) -> u8 {
    (instr >> 12 & 0b111) as u8
}

fn decode_func7(instr: u32) -> u8 {
    (instr >> 25) as u8
}

fn decode_rd(instr: u32) -> u8 {
    (instr >> 7 & 0x01f) as u8
}

fn decode_rs1(instr: u32) -> u8 {
    (instr >> 15 & 0x01f) as u8
}

fn decode_rs2(instr: u32) -> u8 {
    (instr >> 20 & 0b1_1111) as u8
}

fn decode_imm_i(instr: u32) -> u16 {
    (instr >> 20) as u16
}

fn decode_imm_s(instr: u32) -> u16 {
    (instr >> 7 & 0b1_1111 | instr >> 20 & 0b1111_1110_0000) as u16
}

fn decode_imm_b(instr: u32) -> u16 {
    (instr >> 8 & 0b1111
        | instr >> 21 & 0b11_1111_0000
        | instr << 3 & 0b100_0000_0000
        | instr >> 20 & 0b1000_0000_0000) as u16
}

fn decode_imm_u(instr: u32) -> u32 {
    instr >> 12
}

fn decode_imm_j(instr: u32) -> u32 {
    instr >> 21 & 0b11_1111_1111
        | instr >> 10 & 0b100_0000_0000
        | instr >> 1 & 0b111_1111_1000_0000_0000
        | instr >> 12 & 0b1000_0000_0000_0000_0000
}

fn write_regs_to_output_file(regs: &[u32]) -> Result<(), Error> {
    let mut data: Vec<u8> = vec![0; 32 * 4];
    for reg_idx in 0..32 {
        for reg_byte_idx in 0..4 {
            data[reg_idx * 4 + reg_byte_idx] = (regs[reg_idx] >> (8 * reg_byte_idx) & 0xff) as u8;
        }
    }
    let mut output = File::create("./test.res").expect("Unable to create test.res file");
    output.write_all(&data)
}

fn main() {
    let mut pc: u32 = 0;
    let mut regs: Vec<u32> = vec![0; 32];

    let mut memory: Vec<u8> = vec![0; 1_048_576];

    let progr: Vec<u32> = vec![
        0x00200093, // addi x1 x0 2
        0x00300113, // addi x2 x0 3
        0x002081b3, // add x3 x1 x2
    ];

    println!("Starting simulation");

    loop {
        let instr = progr[(pc >> 2) as usize];
        let opcode = instr & 0x7f;

        match opcode {
            0b0110111 => {
                // LUI
                let rd = decode_rd(instr);
                let imm = decode_imm_u(instr);
                regs[rd as usize] = imm;
            }
            0b0010111 => {
                // AUIPC
                let rd = decode_rd(instr);
                let imm = decode_imm_u(instr);
                regs[rd as usize] = pc + imm;
            }
            0b1101111 => {
                // JAL
                let rd = decode_rd(instr);
                let imm = decode_imm_j(instr);
                todo!()
            }
            0b1100111 => {
                // JALR
                let rd = decode_rd(instr);
                let rs1 = decode_rs1(instr);
                let imm = decode_imm_i(instr);
                todo!()
            }
            0b0001111 => {
                // PAUSE
                todo!()
            }
            0b1110011 => {
                // ECALL
                todo!()
            }
            0b1100011 => {
                // Branch
                let rs1 = decode_rs1(instr);
                let rs2 = decode_rs2(instr);
                let imm = decode_imm_b(instr);
                let func3 = decode_func3(instr);
                match func3 {
                    0b000 => {
                        // BEQ
                        todo!()
                    }
                    0b001 => {
                        // BNE
                        todo!()
                    }
                    0b100 => {
                        // BLT
                        todo!()
                    }
                    0b101 => {
                        // BGE
                        todo!()
                    }
                    0b110 => {
                        // BLTU
                        todo!()
                    }
                    0b111 => {
                        // BGEU
                        todo!()
                    }
                    _ => {
                        println!("Unknown func3 value for a branch instruction");
                        exit(1)
                    }
                }
            }
            0b0000011 => {
                // Load
                let rd = decode_rd(instr);
                let rs1 = decode_rs1(instr);
                let imm = decode_imm_i(instr);
                let func3 = decode_func3(instr);
                match func3 {
                    0b000 | 0b100 => {
                        // LB & LBU
                        let address = (regs[rs1 as usize] + (imm as u32)) as usize;
                        regs[rd as usize] = memory[address] as u32;
                    }
                    0b001 | 0b101 => {
                        // LH & LHU
                        let address = (regs[rs1 as usize] + (imm as u32)) as usize;
                        let right_half = memory[address] as u16;
                        let left_half = memory[address + 1] as u16;

                        let full = right_half | (left_half << 8);

                        regs[rd as usize] = full as u32;
                    }
                    0b010 => {
                        // LW
                        let address = (regs[rs1 as usize] + (imm as u32)) as usize;
                        // Byte order from least significant to most significant (little endian)
                        let byte1 = memory[address] as u32;
                        let byte2 = memory[address + 1] as u32;
                        let byte3 = memory[address + 2] as u32;
                        let byte4 = memory[address + 3] as u32;

                        let full = byte1 | (byte2 << 8) | (byte3 << 16) | (byte4 << 24);

                        regs[rd as usize] = full;
                    }
                    _ => {
                        println!("Unknown func3 value for a load instruction");
                        exit(1)
                    }
                }
            }
            0b0100011 => {
                // Store
                let rs1 = decode_rs1(instr);
                let rs2 = decode_rs2(instr);
                let imm = decode_imm_s(instr);
                let func3 = decode_func3(instr);
                match func3 {
                    0b000 => {
                        // SB
                        let address = (regs[rs1 as usize] + (imm as u32)) as usize;
                        memory[address] = regs[rs2 as usize] as u8;
                    }
                    0b001 => {
                        // SH
                        let address = (regs[rs1 as usize] + (imm as u32)) as usize;
                        let full = regs[rs2 as usize];
                        let right_half = (full & 0xFF) as u8;
                        let left_half = (full >> 8) as u8;

                        memory[address] = right_half;
                        memory[address + 1] = left_half;
                    }
                    0b010 => {
                        // SW
                        let address = (regs[rs1 as usize] + (imm as u32)) as usize;
                        let full = regs[rs2 as usize];
                        // Byte order from least significant to most significant (little endian)
                        let byte1 = (full & 0xFF) as u8;
                        let byte2 = ((full >> 8) & 0xFF) as u8;
                        let byte3 = ((full >> 16) & 0xFF) as u8;
                        let byte4 = ((full >> 24) & 0xFF) as u8;

                        memory[address] = byte1;
                        memory[address + 1] = byte2;
                        memory[address + 2] = byte3;
                        memory[address + 3] = byte4;
                    }
                    _ => {
                        println!("Unknown func3 value for a store instruction");
                        exit(1)
                    }
                }
            }
            0b0010011 => {
                // I-type or shifting
                let rd = decode_rd(instr);
                let rs1 = decode_rs1(instr);
                let imm = decode_imm_i(instr);
                let shamt = decode_rs2(instr);
                let func3 = decode_func3(instr);
                match func3 {
                    0b000 => {
                        // ADDI
                        regs[rd as usize] = regs[rs1 as usize] + (imm as u32);
                    }
                    0b010 => {
                        // SLTI
                        regs[rd as usize] = match (regs[rs1 as usize] as i32) < (imm as i32) {
                            true => 1,
                            false => 0,
                        }
                    }
                    0b011 => {
                        // SLTIU
                        regs[rd as usize] = match regs[rs1 as usize] < (imm as u32) {
                            true => 1,
                            false => 0,
                        }
                    }
                    0b100 => {
                        // XORI
                        regs[rd as usize] = regs[rs1 as usize] ^ (imm as u32);
                    }
                    0b110 => {
                        // ORI
                        regs[rd as usize] = regs[rs1 as usize] | (imm as u32);
                    }
                    0b111 => {
                        // ANDI
                        regs[rd as usize] = regs[rs1 as usize] & (imm as u32);
                    }
                    0b001 => {
                        // SLLI
                        regs[rd as usize] = regs[rs1 as usize] << shamt;
                    }
                    0b101 => {
                        let func7 = decode_func7(instr);
                        match func7 {
                            0b0000000 => {
                                // SRLI
                                regs[rd as usize] = regs[rs1 as usize] >> shamt;
                            }
                            0b0100000 => {
                                // SRAI
                                regs[rd as usize] =
                                    ((regs[rs1 as usize] as i32) >> (shamt as i8)) as u32;
                            }
                            _ => {
                                println!("Unknown func7 value for a shifting instruction");
                                exit(1)
                            }
                        }
                    }
                    _ => {
                        println!("Unknown func3 value for an I-type or shitfting instruction");
                        exit(1)
                    }
                }
            }
            0b0110011 => {
                // R-type
                let rd = decode_rd(instr);
                let rs1 = decode_rs1(instr);
                let rs2 = decode_rs2(instr);
                let func3 = decode_func3(instr);
                match func3 {
                    0b000 => {
                        let func7 = decode_func7(instr);
                        match func7 {
                            0b0000000 => {
                                // ADD
                                regs[rd as usize] = regs[rs1 as usize] + regs[rs2 as usize];
                            }
                            0b0100000 => {
                                // SUB
                                regs[rd as usize] = regs[rs1 as usize] - regs[rs2 as usize];
                            }
                            _ => {
                                println!("Unknown func7 value for ADD or SUB instruction");
                                exit(1)
                            }
                        }
                    }
                    0b001 => {
                        // SLL
                        regs[rd as usize] = regs[rs1 as usize] << regs[rs2 as usize];
                    }
                    0b010 => {
                        // SLT
                        regs[rd as usize] =
                            match (regs[rs1 as usize] as i32) < (regs[rs2 as usize] as i32) {
                                true => 1,
                                false => 0,
                            };
                    }
                    0b011 => {
                        // SLTU
                        regs[rd as usize] = match regs[rs1 as usize] < regs[rs2 as usize] {
                            true => 1,
                            false => 0,
                        };
                    }
                    0b100 => {
                        // XOR
                        regs[rd as usize] = regs[rs1 as usize] ^ regs[rs2 as usize];
                    }
                    0b101 => {
                        let func7 = decode_func7(instr);
                        match func7 {
                            0b0000000 => {
                                // SRL
                                regs[rd as usize] = regs[rs1 as usize] >> regs[rs2 as usize];
                            }
                            0b0100000 => {
                                // SRA
                                regs[rd as usize] =
                                    (regs[rs1 as usize] as i32 >> regs[rs2 as usize]) as u32;
                            }
                            _ => {
                                println!("Unknown func7 value for SRL or SRA instruction");
                                exit(1)
                            }
                        }
                    }
                    0b110 => {
                        // OR
                        regs[rd as usize] = regs[rs1 as usize] | regs[rs2 as usize];
                    }
                    0b111 => {
                        // AND
                        regs[rd as usize] = regs[rs1 as usize] & regs[rs2 as usize];
                    }
                    _ => {
                        println!("Unknown func3 value for a R-type instruction");
                        exit(1)
                    }
                }
            }
            _ => {
                println!("Opcode is unknown or not implemented");
                exit(1)
            }
        }

        pc += 4;

        if (pc >> 2) as usize >= progr.len() {
            break;
        }
        for (i, reg) in regs.iter().enumerate() {
            println!("Reg {i} = {reg}")
        }
        println!()
    }
    println!("Exiting");

    let addlarge_test_regs: Vec<u32> = vec![
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x80000001, 0x7ffffffe, 0xffffffff, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x0000000a, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000, 0x00000000,
        0x00000000, 0x00000000, 0x00000000, 0x00000000,
    ];

    match write_regs_to_output_file(&addlarge_test_regs) {
        Ok(_) => (),
        Err(error) => panic!("Error in writing registers to output file: {error:?}"),
    }
}

#[cfg(test)]
mod tests {

    // use super::*; Uncomment when we make the tests create the simulator object.
    use std::{ffi::OsStr, fs, path::Path};

    #[test]
    fn task_1_tests() {
        let paths = match fs::read_dir("./autotest/task1") {
            Ok(r) => r,
            Err(error) => panic!("Error in reading test folder content: {error:?}"),
        };

        let mut last_run_file = OsStr::new("").to_os_string();

        for path in paths {
            match path {
                Ok(file) => {
                    let file_with_ext = file.file_name().into_string().unwrap();
                    let file_without_ext = Path::new(&file_with_ext).file_stem().unwrap();

                    if !file_without_ext.eq(&last_run_file) {
                        let expected_bytes = match fs::read(format!(
                            "./autotest/task1/{0}.res",
                            file_without_ext.to_str().unwrap()
                        )) {
                            Ok(bytes) => bytes,
                            Err(error) => {
                                panic!("Error in reading expected output file: {error:?}")
                            }
                        };

                        let actual_bytes = match fs::read("./test.res") {
                            Ok(bytes) => bytes,
                            Err(error) => panic!("Error in reading actual output file: {error:?}"),
                        };

                        let equal = expected_bytes.eq(&actual_bytes);

                        if !equal {
                            println!(
                                "--- {0} is not equal ---",
                                file_without_ext.to_str().unwrap()
                            );
                            assert_eq!(expected_bytes, actual_bytes);
                        }

                        last_run_file = file_without_ext.to_os_string();
                    }
                }
                Err(error) => panic!("Error in reading file entry: {error:?}"),
            }
        }
    }
}
