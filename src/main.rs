use std::{
    env, fs,
    fs::File,
    io::{Error, Write},
    path::Path,
    process::exit,
};

fn decode_func3(instr: u32) -> i8 {
    (instr >> 12 & 0b111) as i8
}

fn decode_func7(instr: u32) -> i8 {
    (instr >> 25) as i8
}

fn decode_rd(instr: u32) -> i8 {
    (instr >> 7 & 0x01f) as i8
}

fn decode_rs1(instr: u32) -> i8 {
    (instr >> 15 & 0x01f) as i8
}

fn decode_rs2(instr: u32) -> i8 {
    (instr >> 20 & 0b1_1111) as i8
}

fn decode_imm_i(instr: u32) -> i32 {
    (instr as i32) >> 20
}

fn decode_imm_s(instr: u32) -> i32 {
    let instr_i = instr as i32;
    ((instr & 0xFE00_0000) as i32 | instr_i << 13 & 0x1F0_0000) >> 20
}

fn decode_imm_b(instr: u32) -> i32 {
    ((instr & 0x80000000) as i32
        | (instr as i32) << 23 & 0x40000000
        | (instr as i32) >> 1 & 0x3F000000
        | (instr as i32) << 12 & 0xF00000)
        >> 19
}

fn decode_imm_u(instr: u32) -> i32 {
    (instr & 0xFFFFF000) as i32
}

fn decode_imm_j(instr: u32) -> i32 {
    let instr_i = instr as i32;

    ((instr & 0x8000_0000) as i32
        | instr_i << 11 & 0x7F80_0000
        | instr_i << 2 & 0x40_0000
        | instr_i >> 9 & 0x3F_F000)
        >> 11
}

fn write_regs_to_output_file(regs: &[i32], output_path: String) -> Result<(), Error> {
    let mut data: Vec<u8> = vec![0; 32 * 4];
    for reg_idx in 0..32 {
        for reg_byte_idx in 0..4 {
            data[reg_idx * 4 + reg_byte_idx] = (regs[reg_idx] >> (8 * reg_byte_idx) & 0xff) as u8;
        }
    }
    let mut output = File::create(output_path).expect("Unable to create test.res file");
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

fn read_file_as_u32_vec(path: &str, memory: &mut [i8]) -> Vec<u32> {
    let data: Vec<u8> = fs::read(path).expect("Failed to read file");

    for i in 0..data.len() {
        memory[i] = data[i] as i8;
    }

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
    simulate(String::from(""), String::from("output.res"));
}

fn simulate(mut path: String, output_path: String) {
    if path.eq("") {
        let args: Vec<String> = env::args().collect();
        if !is_valid_input() {
            return;
        }
        path = args[1].to_owned();
    }

    let mut memory: Vec<i8> = vec![0; 1_048_576];
    let progr = read_file_as_u32_vec(&path, &mut memory);
    print_bin(&progr);

    let mut pc: i32 = 0;
    let mut regs: Vec<i32> = vec![0; 32];
    let mut counter = 0;

    println!("Starting simulation");

    loop {
        let instr = progr[(pc >> 2) as usize];
        let opcode = instr & 0x7f;
        println!("Instruction = {:032b}", instr);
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
                regs[rd as usize] = pc + 4;
                pc += imm - 4;
            }
            0b1100111 => {
                // JALR
                let rd = decode_rd(instr);
                let rs1 = decode_rs1(instr);
                let imm = decode_imm_i(instr);
                regs[rd as usize] = pc + 4;
                pc = regs[rs1 as usize] + imm - 4;
            }
            0b0001111 => {
                // PAUSE
                todo!()
            }
            0b1110011 => {
                // ECALL
                if regs[17] == 10 {
                    break;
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
                        if regs[rs1 as usize] == regs[rs2 as usize] {
                            pc += imm - 4;
                        }
                    }
                    0b001 => {
                        // BNE
                        if regs[rs1 as usize] != regs[rs2 as usize] {
                            pc += imm - 4;
                        }
                    }
                    0b100 => {
                        // BLT
                        if (regs[rs1 as usize] as i32) < (regs[rs2 as usize] as i32) {
                            pc += imm - 4;
                        }
                    }
                    0b101 => {
                        // BGE
                        if (regs[rs1 as usize] as i32) >= (regs[rs2 as usize] as i32) {
                            pc += imm - 4;
                        }
                    }
                    0b110 => {
                        // BLTU
                        if (regs[rs1 as usize] as u32) < (regs[rs2 as usize] as u32) {
                            pc += imm - 4;
                        }
                    }
                    0b111 => {
                        // BGEU
                        if (regs[rs1 as usize] as u32) >= (regs[rs2 as usize] as u32) {
                            pc += imm - 4;
                        }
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
                        let address = (regs[rs1 as usize] + imm) as usize;
                        regs[rd as usize] = memory[address] as i32;
                    }
                    0b100 => {
                        // LBU
                        let address = ((regs[rs1 as usize] as u32) + (imm as u32)) as usize;
                        regs[rd as usize] = (memory[address] as i32) & 0xFF;
                    }
                    0b001 => {
                        // LH
                        let address = (regs[rs1 as usize] + imm) as usize;
                        let right_half = (memory[address] as i16) & 0xFF;
                        let left_half = memory[address + 1] as i16;

                        let full = right_half | (left_half << 8);

                        regs[rd as usize] = full as i32;
                    }
                    0b101 => {
                        // LHU
                        let address = ((regs[rs1 as usize] as u32) + (imm as u32)) as usize;
                        let right_half = (memory[address] as i16) & 0xFF;
                        let left_half = memory[address + 1] as i16;

                        let full = right_half | (left_half << 8);

                        regs[rd as usize] = (full as i32) & 0xFFFF;
                    }
                    0b010 => {
                        // LW
                        let address = (regs[rs1 as usize] + imm) as usize;
                        // Byte order from least significant to most significant (little endian)
                        let byte1 = (memory[address] as i32) & 0xFF;
                        let byte2 = (memory[address + 1] as i32) & 0xFF;
                        let byte3 = (memory[address + 2] as i32) & 0xFF;
                        let byte4 = memory[address + 3] as i32;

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
                        let address = (regs[rs1 as usize] + imm) as usize;
                        memory[address] = (regs[rs2 as usize] & 0xFF) as i8;
                    }
                    0b001 => {
                        // SH
                        let address = (regs[rs1 as usize] + imm) as usize;
                        let full = regs[rs2 as usize];
                        let right_half = (full & 0xFF) as i8;
                        let left_half = ((full >> 8) & 0xFF) as i8;

                        memory[address] = right_half;
                        memory[address + 1] = left_half;
                    }
                    0b010 => {
                        // SW
                        let address = (regs[rs1 as usize] + imm) as usize;
                        let full = regs[rs2 as usize];
                        // Byte order from least significant to most significant (little endian)
                        let byte1 = (full & 0xFF) as i8;
                        let byte2 = ((full >> 8) & 0xFF) as i8;
                        let byte3 = ((full >> 16) & 0xFF) as i8;
                        let byte4 = ((full >> 24) & 0xFF) as i8;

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
                        regs[rd as usize] = regs[rs1 as usize] + imm;
                    }
                    0b010 => {
                        // SLTI
                        regs[rd as usize] = match regs[rs1 as usize] < imm {
                            true => 1,
                            false => 0,
                        }
                    }
                    0b011 => {
                        // SLTIU
                        regs[rd as usize] = match (regs[rs1 as usize] as u32) < (imm as u32) {
                            true => 1,
                            false => 0,
                        }
                    }
                    0b100 => {
                        // XORI
                        regs[rd as usize] = regs[rs1 as usize] ^ imm;
                    }
                    0b110 => {
                        // ORI
                        regs[rd as usize] = regs[rs1 as usize] | imm;
                    }
                    0b111 => {
                        // ANDI
                        regs[rd as usize] = regs[rs1 as usize] & imm;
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
                                regs[rd as usize] = ((regs[rs1 as usize] as u32) >> shamt) as i32;
                            }
                            0b0100000 => {
                                // SRAI
                                regs[rd as usize] = regs[rs1 as usize] >> shamt;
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
                        regs[rd as usize] = match regs[rs1 as usize] < regs[rs2 as usize] {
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
                                regs[rd as usize] =
                                    ((regs[rs1 as usize] as u32) >> regs[rs2 as usize]) as i32;
                            }
                            0b0100000 => {
                                // SRA
                                regs[rd as usize] = regs[rs1 as usize] >> regs[rs2 as usize];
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

        regs[0] = 0;
        counter += 1;
        println!("After instruction {}", counter);
        for (i, reg) in regs.iter().enumerate() {
            println!("Reg {i} = {reg}")
        }
        println!()
    }
    match write_regs_to_output_file(&regs, output_path) {
        Ok(_) => (),
        Err(error) => {
            panic!("Error in writing registers to output file: {error:?}")
        }
    }
}

#[cfg(test)]
mod tests {

    use super::*; //Uncomment when we make the tests create the simulator object.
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

                        simulate(
                            format!(
                                "./autotest/task1/{0}.bin",
                                file_without_ext.to_str().unwrap(),
                            ),
                            String::from("task1.res"),
                        );

                        let actual_bytes = match fs::read("./task1.res") {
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

    #[test]
    fn task_2_tests() {
        let paths = match fs::read_dir("./autotest/task2") {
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
                            "./autotest/task2/{0}.res",
                            file_without_ext.to_str().unwrap()
                        )) {
                            Ok(bytes) => bytes,
                            Err(error) => {
                                panic!("Error in reading expected output file: {error:?}")
                            }
                        };

                        simulate(
                            format!(
                                "./autotest/task2/{0}.bin",
                                file_without_ext.to_str().unwrap()
                            ),
                            String::from("task2.res"),
                        );

                        let actual_bytes = match fs::read("./task2.res") {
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

    #[test]
    fn task_3_tests() {
        let paths = match fs::read_dir("./autotest/task3") {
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
                            "./autotest/task3/{0}.res",
                            file_without_ext.to_str().unwrap()
                        )) {
                            Ok(bytes) => bytes,
                            Err(error) => {
                                panic!("Error in reading expected output file: {error:?}")
                            }
                        };

                        simulate(
                            format!(
                                "./autotest/task3/{0}.bin",
                                file_without_ext.to_str().unwrap()
                            ),
                            String::from("task3.res"),
                        );

                        let actual_bytes = match fs::read("./task3.res") {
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

    #[test]
    fn task_4_tests() {
        let paths = match fs::read_dir("./autotest/task4") {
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
                            "./autotest/task4/{0}.res",
                            file_without_ext.to_str().unwrap()
                        )) {
                            Ok(bytes) => bytes,
                            Err(error) => {
                                panic!("Error in reading expected output file: {error:?}")
                            }
                        };

                        simulate(
                            format!(
                                "./autotest/task4/{0}.bin",
                                file_without_ext.to_str().unwrap()
                            ),
                            String::from("task4.res"),
                        );

                        let actual_bytes = match fs::read("./task4.res") {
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
