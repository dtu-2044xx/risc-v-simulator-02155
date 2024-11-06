use std::env;
use std::fs;
use std::path::Path;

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
        data32[i] = (data[0 + 4 * i] as u32) << 24
            | (data[1 + 4 * i] as u32) << 16
            | (data[2 + 4 * i] as u32) << 8
            | (data[3 + 4 * i] as u32);
    }

    data32
}

fn print_bin(data: Vec<u32>) {
    println!("\nBinary output of file");
    for (i, byte) in data.iter().enumerate() {
        println!("{:032b} ", byte);
    }
    println!();
    println!();
}

fn main() {
    let args: Vec<String> = env::args().collect();
    is_valid_input();

    let data = read_file_as_u32_vec(&args[1]);
    print_bin(data);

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
        let imm = instr >> 20;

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
