use std::process::exit;

fn main() {
    let mut pc: u32 = 0;
    let mut regs: Vec<u32> = vec![0; 4];

    let progr: Vec<u32> = vec![
        0x00200093, // addi x1 x0 2
        0x00300113, // addi x2 x0 3
        0x002081b3, // add x3 x1 x2
    ];

    println!("Starting simulation");

    loop {
        let instr = progr[(pc >> 2) as usize];
        let opcode = instr & 0x7f;
        let rd = (instr >> 7) & 0x01f;
        let rs1 = (instr >> 15) & 0x01f;
        let rs2 = instr >> 20 & 0b1_1111;
        let imm_i = instr >> 20;
        let imm_s = instr >> 7 & 0b1_1111 | instr >> 20 & 0b1111_1110_0000;
        let imm_b = instr >> 8 & 0b1111
            | instr >> 21 & 0b11_1111_0000
            | instr << 3 & 0b100_0000_0000
            | instr >> 20 & 0b1000_0000_0000;
        let imm_u = instr >> 12;
        let imm_j = instr >> 21 & 0b11_1111_1111
            | instr >> 10 & 0b100_0000_0000
            | instr >> 1 & 0b111_1111_1000_0000_0000
            | instr >> 12 & 0b1000_0000_0000_0000_0000;

        match opcode {
            0b0110111 => {
                // LUI
                todo!()
            }
            0b0010111 => {
                // AUIPC
                todo!()
            }
            0b1101111 => {
                // JAL
                todo!()
            }
            0b1100111 => {
                // JALR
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
                let func3 = instr >> 12 & 0b111;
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
                let func3 = instr >> 12 & 0b111;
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
                let func3 = instr >> 12 & 0b111;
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
                let func3 = instr >> 12 & 0b111;
                match func3 {
                    0b000 => {
                        // ADDI
                        todo!()
                    }
                    0b010 => {
                        // SLTI
                        todo!()
                    }
                    0b011 => {
                        // SLTIU
                        todo!()
                    }
                    0b100 => {
                        // XORI
                        todo!()
                    }
                    0b110 => {
                        // ORI
                        todo!()
                    }
                    0b111 => {
                        // ANDI
                        todo!()
                    }
                    0b001 => {
                        // SLLI
                        todo!()
                    }
                    0b101 => {
                        let func7 = instr >> 25;
                        match func7 {
                            0b0000000 => {
                                // SRLI
                                todo!()
                            }
                            0b0100000 => {
                                // SRAI
                                todo!()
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
                let func3 = instr >> 12 & 0b111;
                match func3 {
                    0b000 => {
                        let func7 = instr >> 25;
                        match func7 {
                            0b0000000 => {
                                // ADD
                                todo!()
                            }
                            0b0100000 => {
                                // SUB
                                todo!()
                            }
                            _ => {
                                println!("Unknown func7 value for ADD or SUB instruction");
                                exit(1)
                            }
                        }
                    }
                    0b001 => {
                        // SLL
                        todo!()
                    }
                    0b010 => {
                        // SLT
                        todo!()
                    }
                    0b011 => {
                        // SLTU
                        todo!()
                    }
                    0b100 => {
                        // XOR
                        todo!()
                    }
                    0b101 => {
                        let func7 = instr >> 25;
                        match func7 {
                            0b0000000 => {
                                // SRL
                                todo!()
                            }
                            0b0100000 => {
                                // SRA
                                todo!()
                            }
                            _ => {
                                println!("Unknown func7 value for SRL or SRA instruction");
                                exit(1)
                            }
                        }
                    }
                    0b110 => {
                        // OR
                        todo!()
                    }
                    0b111 => {
                        // AND
                        todo!()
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
    println!("Exiting")
}
