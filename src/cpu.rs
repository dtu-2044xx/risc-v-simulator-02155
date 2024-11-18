use crate::decoders::*;
use std::{
    env,
    fs::{read, File},
    io::{Error, Write},
    path::Path,
    process::exit,
};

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

pub struct Cpu {
    pub memory: Vec<i8>,
    pub registers: Vec<i32>,
    pub pc: i32,
}

impl Cpu {
    pub fn new(binary_file_path: &str) -> Option<Cpu> {
        println!("{}", binary_file_path);
        let mut cpu = Cpu {
            memory: vec![0; 1_048_576],
            pc: 0,
            registers: vec![0; 32],
        };

        let mut path: String = binary_file_path.to_string();

        if binary_file_path.eq("") {
            let args: Vec<String> = env::args().collect();
            if !is_valid_input() {
                return None;
            }
            path = args[1].clone();
        }

        let input_data: Vec<u8> = read(path).expect("Failed to read file");

        for (i, elem) in input_data.iter().enumerate() {
            cpu.memory[i] = *elem as i8;
        }

        Some(cpu)
    }

    pub fn write_regs_to_output_file(&self, output_path: String) -> Result<(), Error> {
        let mut data: Vec<u8> = vec![0; 32 * 4];
        for reg_idx in 0..32 {
            for reg_byte_idx in 0..4 {
                data[reg_idx * 4 + reg_byte_idx] =
                    (self.registers[reg_idx] >> (8 * reg_byte_idx) & 0xff) as u8;
            }
        }
        let mut output = File::create(output_path).expect("Unable to create test.res file");
        output.write_all(&data)
    }

    pub fn simulate(&mut self, output_path: String) {
        println!("Starting simulation");

        loop {
            let instr = ((self.memory[(self.pc + 3) as usize] as u8) as u32) << 24
                | ((self.memory[(self.pc + 2) as usize] as u8) as u32) << 16
                | ((self.memory[(self.pc + 1) as usize] as u8) as u32) << 8
                | ((self.memory[self.pc as usize] as u8) as u32);
            let opcode = instr & 0x7f;
            match opcode {
                0b0110111 => {
                    // LUI
                    let rd = decode_rd(instr);
                    let imm = decode_imm_u(instr);
                    self.registers[rd as usize] = imm;
                }
                0b0010111 => {
                    // AUIPC
                    let rd = decode_rd(instr);
                    let imm = decode_imm_u(instr);
                    self.registers[rd as usize] = self.pc + imm;
                }
                0b1101111 => {
                    // JAL
                    let rd = decode_rd(instr);
                    let imm = decode_imm_j(instr);
                    self.registers[rd as usize] = self.pc + 4;
                    self.pc += imm - 4;
                }
                0b1100111 => {
                    // JALR
                    let rd = decode_rd(instr);
                    let rs1 = decode_rs1(instr);
                    let imm = decode_imm_i(instr);
                    self.registers[rd as usize] = self.pc + 4;
                    self.pc = self.registers[rs1 as usize] + imm - 4;
                }
                0b0001111 => {
                    // PAUSE
                    todo!()
                }
                0b1110011 => {
                    // ECALL
                    if self.registers[17] == 10 {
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
                            if self.registers[rs1 as usize] == self.registers[rs2 as usize] {
                                self.pc += imm - 4;
                            }
                        }
                        0b001 => {
                            // BNE
                            if self.registers[rs1 as usize] != self.registers[rs2 as usize] {
                                self.pc += imm - 4;
                            }
                        }
                        0b100 => {
                            // BLT
                            if (self.registers[rs1 as usize] as i32)
                                < (self.registers[rs2 as usize] as i32)
                            {
                                self.pc += imm - 4;
                            }
                        }
                        0b101 => {
                            // BGE
                            if (self.registers[rs1 as usize] as i32)
                                >= (self.registers[rs2 as usize] as i32)
                            {
                                self.pc += imm - 4;
                            }
                        }
                        0b110 => {
                            // BLTU
                            if (self.registers[rs1 as usize] as u32)
                                < (self.registers[rs2 as usize] as u32)
                            {
                                self.pc += imm - 4;
                            }
                        }
                        0b111 => {
                            // BGEU
                            if (self.registers[rs1 as usize] as u32)
                                >= (self.registers[rs2 as usize] as u32)
                            {
                                self.pc += imm - 4;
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
                            let address = (self.registers[rs1 as usize] + imm) as usize;
                            self.registers[rd as usize] = self.memory[address] as i32;
                        }
                        0b100 => {
                            // LBU
                            let address =
                                ((self.registers[rs1 as usize] as u32) + (imm as u32)) as usize;
                            self.registers[rd as usize] = (self.memory[address] as i32) & 0xFF;
                        }
                        0b001 => {
                            // LH
                            let address = (self.registers[rs1 as usize] + imm) as usize;
                            let right_half = (self.memory[address] as i16) & 0xFF;
                            let left_half = self.memory[address + 1] as i16;

                            let full = right_half | (left_half << 8);

                            self.registers[rd as usize] = full as i32;
                        }
                        0b101 => {
                            // LHU
                            let address =
                                ((self.registers[rs1 as usize] as u32) + (imm as u32)) as usize;
                            let right_half = (self.memory[address] as i16) & 0xFF;
                            let left_half = self.memory[address + 1] as i16;

                            let full = right_half | (left_half << 8);

                            self.registers[rd as usize] = (full as i32) & 0xFFFF;
                        }
                        0b010 => {
                            // LW
                            let address = (self.registers[rs1 as usize] + imm) as usize;
                            // Byte order from least significant to most significant (little endian)
                            let byte1 = (self.memory[address] as i32) & 0xFF;
                            let byte2 = (self.memory[address + 1] as i32) & 0xFF;
                            let byte3 = (self.memory[address + 2] as i32) & 0xFF;
                            let byte4 = self.memory[address + 3] as i32;

                            let full = byte1 | (byte2 << 8) | (byte3 << 16) | (byte4 << 24);

                            self.registers[rd as usize] = full;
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
                            let address = (self.registers[rs1 as usize] + imm) as usize;
                            self.memory[address] = (self.registers[rs2 as usize] & 0xFF) as i8;
                        }
                        0b001 => {
                            // SH
                            let address = (self.registers[rs1 as usize] + imm) as usize;
                            let full = self.registers[rs2 as usize];
                            let right_half = (full & 0xFF) as i8;
                            let left_half = ((full >> 8) & 0xFF) as i8;

                            self.memory[address] = right_half;
                            self.memory[address + 1] = left_half;
                        }
                        0b010 => {
                            // SW
                            let address = (self.registers[rs1 as usize] + imm) as usize;
                            let full = self.registers[rs2 as usize];
                            // Byte order from least significant to most significant (little endian)
                            let byte1 = (full & 0xFF) as i8;
                            let byte2 = ((full >> 8) & 0xFF) as i8;
                            let byte3 = ((full >> 16) & 0xFF) as i8;
                            let byte4 = ((full >> 24) & 0xFF) as i8;

                            self.memory[address] = byte1;
                            self.memory[address + 1] = byte2;
                            self.memory[address + 2] = byte3;
                            self.memory[address + 3] = byte4;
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
                            self.registers[rd as usize] = self.registers[rs1 as usize] + imm;
                        }
                        0b010 => {
                            // SLTI
                            self.registers[rd as usize] = match self.registers[rs1 as usize] < imm {
                                true => 1,
                                false => 0,
                            }
                        }
                        0b011 => {
                            // SLTIU
                            self.registers[rd as usize] =
                                match (self.registers[rs1 as usize] as u32) < (imm as u32) {
                                    true => 1,
                                    false => 0,
                                }
                        }
                        0b100 => {
                            // XORI
                            self.registers[rd as usize] = self.registers[rs1 as usize] ^ imm;
                        }
                        0b110 => {
                            // ORI
                            self.registers[rd as usize] = self.registers[rs1 as usize] | imm;
                        }
                        0b111 => {
                            // ANDI
                            self.registers[rd as usize] = self.registers[rs1 as usize] & imm;
                        }
                        0b001 => {
                            // SLLI
                            self.registers[rd as usize] = self.registers[rs1 as usize] << shamt;
                        }
                        0b101 => {
                            let func7 = decode_func7(instr);
                            match func7 {
                                0b0000000 => {
                                    // SRLI
                                    self.registers[rd as usize] =
                                        ((self.registers[rs1 as usize] as u32) >> shamt) as i32;
                                }
                                0b0100000 => {
                                    // SRAI
                                    self.registers[rd as usize] =
                                        self.registers[rs1 as usize] >> shamt;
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
                                    self.registers[rd as usize] =
                                        self.registers[rs1 as usize] + self.registers[rs2 as usize];
                                }
                                0b0100000 => {
                                    // SUB
                                    self.registers[rd as usize] =
                                        self.registers[rs1 as usize] - self.registers[rs2 as usize];
                                }
                                _ => {
                                    println!("Unknown func7 value for ADD or SUB instruction");
                                    exit(1)
                                }
                            }
                        }
                        0b001 => {
                            // SLL
                            self.registers[rd as usize] =
                                self.registers[rs1 as usize] << self.registers[rs2 as usize];
                        }
                        0b010 => {
                            // SLT
                            self.registers[rd as usize] =
                                match self.registers[rs1 as usize] < self.registers[rs2 as usize] {
                                    true => 1,
                                    false => 0,
                                };
                        }
                        0b011 => {
                            // SLTU
                            self.registers[rd as usize] =
                                match self.registers[rs1 as usize] < self.registers[rs2 as usize] {
                                    true => 1,
                                    false => 0,
                                };
                        }
                        0b100 => {
                            // XOR
                            self.registers[rd as usize] =
                                self.registers[rs1 as usize] ^ self.registers[rs2 as usize];
                        }
                        0b101 => {
                            let func7 = decode_func7(instr);
                            match func7 {
                                0b0000000 => {
                                    // SRL
                                    self.registers[rd as usize] = ((self.registers[rs1 as usize]
                                        as u32)
                                        >> self.registers[rs2 as usize])
                                        as i32;
                                }
                                0b0100000 => {
                                    // SRA
                                    self.registers[rd as usize] = self.registers[rs1 as usize]
                                        >> self.registers[rs2 as usize];
                                }
                                _ => {
                                    println!("Unknown func7 value for SRL or SRA instruction");
                                    exit(1)
                                }
                            }
                        }
                        0b110 => {
                            // OR
                            self.registers[rd as usize] =
                                self.registers[rs1 as usize] | self.registers[rs2 as usize];
                        }
                        0b111 => {
                            // AND
                            self.registers[rd as usize] =
                                self.registers[rs1 as usize] & self.registers[rs2 as usize];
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

            self.pc += 4;

            if (self.pc >> 2) as usize >= self.memory.len() >> 2 {
                break;
            }

            self.registers[0] = 0;
            for (i, reg) in self.registers.iter().enumerate() {
                println!("Reg {i} = {reg}")
            }
            println!()
        }
        match self.write_regs_to_output_file(output_path) {
            Ok(_) => (),
            Err(error) => {
                panic!("Error in writing registers to output file: {error:?}")
            }
        }
    }
}
