use std::{
    env, fs,
    fs::File,
    io::{Error, Write},
    path::Path,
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
    instr & 0xFFFFF000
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

fn is_valid_input() -> bool {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        println!("Expected 1 argument");
        return false;
    }

    let path = Path::new(&args[1]);
    if !path.is_file() {
        println!("Expected argumet to be path to file");
        return false;
    }

    println!("The path given is {}.", args[1]);
    true
}

fn read_file_as_u32_vec(path: &str) -> Vec<u32> {
    let data: Vec<u8> = fs::read(path).expect("Failed to read file");

    let num = data.len() / 4;

    let mut data32: Vec<u32> = vec![0; num];

    for i in 0..num {
        data32[i] = (data[4 * i + 3] as u32) << 24
            | (data[4 * i + 2] as u32) << 16
            | (data[4 * i + 1] as u32) << 8
            | (data[4 * i] as u32);
    }

    data32
}

fn print_bin(data: &Vec<u32>) {
    println!("\nBinary output of file");
    for byte in data {
        println!("{:032b} ", byte);
    }
    println!();
    println!();
}

fn main() {
    let args: Vec<String> = env::args().collect();
    is_valid_input();

    let progr = read_file_as_u32_vec(&args[1]);
    print_bin(&progr);

    let mut pc: u32 = 0;
    let mut regs: Vec<u32> = vec![0; 32];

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
                todo!("AUIPC")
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
                if regs[17] == 10 {
                    exit(0);
                }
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
                    0b000 => {
                        // LB
                        todo!()
                    }
                    0b001 => {
                        // LH
                        todo!()
                    }
                    0b010 => {
                        // LW
                        todo!()
                    }
                    0b100 => {
                        // LBU
                        todo!()
                    }
                    0b101 => {
                        // LHU
                        todo!()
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
                        todo!()
                    }
                    0b001 => {
                        // SH
                        todo!()
                    }
                    0b010 => {
                        // Sw
                        todo!()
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
                                regs[rd as usize] = ((regs[rs1 as usize] as i32)
                                    + (regs[rs2 as usize] as i32))
                                    as u32;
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
                println!("Opcode is unknown or not implemented: {:0x}", opcode);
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
