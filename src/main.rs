use std::{
    fs::File,
    io::{Error, Write},
};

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
