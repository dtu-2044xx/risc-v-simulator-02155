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
        let func3 = instr >> 12 & 0b111;
        let func7 = instr >> 25;
        let rd = (instr >> 7) & 0x01f;
        let rs1 = (instr >> 15) & 0x01f;
        let rs2 = instr >> 20 & 0b1_1111;
        let imm_i = instr >> 20;
        let imm_s = instr >> 7 & 0b1_1111 | instr >> 20 & 0b1111_1110_0000;
        let imm_b = instr >> 8 & 0b1111 | instr >> 21 & 0b11_1111_0000 | instr << 3 & 0b100_0000_0000 | instr >> 20 & 0b1000_0000_0000;
        let imm_u = instr >> 12;
        let imm_j = instr >> 21 & 0b11_1111_1111 | instr >> 10 & 0b100_0000_0000 | instr >> 1 & 0b111_1111_1000_0000_0000 | instr >> 12 & 0b1000_0000_0000_0000_0000;

        match opcode {
            0x13 => regs[rd as usize] = regs[rs1 as usize] + imm,
            _ => println!("Opcode {opcode} has not been implemented"),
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
