mod cpu;
mod decoders;

use cpu::Cpu;
use std::{env, path::Path, process::exit};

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

fn main() {
    let args: Vec<String> = env::args().collect();
    if !is_valid_input() {
        return;
    }
    let path = args[1].clone();
    let mut cpu = match Cpu::new(&path) {
        None => exit(1),
        Some(cpu) => cpu,
    };
    Cpu::simulate(&mut cpu, String::from("output.res"));
}

#[cfg(test)]
mod tests {

    use super::*;
    use std::{ffi::OsStr, fs, path::Path};

    fn sim_bin_in_folder(folder_path: &str) {
        let paths = match fs::read_dir(folder_path) {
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
                        let test_name = file_without_ext.to_str().unwrap();
                        let expected_bytes =
                            match fs::read(format!("{}/{}.res", folder_path, test_name)) {
                                Ok(bytes) => bytes,
                                Err(error) => {
                                    panic!("Error in reading expected output file: {error:?}")
                                }
                            };

                        let output_path = format!("./autotest/result/{}.res", test_name);

                        let mut cpu = match Cpu::new(&format!(
                            "{}/{}.bin",
                            folder_path,
                            file_without_ext.to_str().unwrap()
                        )) {
                            None => exit(1),
                            Some(cpu) => cpu,
                        };

                        Cpu::simulate(&mut cpu, output_path.clone());

                        let actual_bytes = match fs::read(output_path) {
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
    fn task_1_tests() {
        sim_bin_in_folder("./autotest/task1");
    }

    #[test]
    fn task_2_tests() {
        sim_bin_in_folder("./autotest/task2");
    }

    #[test]
    fn task_3_tests() {
        sim_bin_in_folder("./autotest/task3");
    }

    #[test]
    fn task_4_tests() {
        sim_bin_in_folder("./autotest/task4");
    }
}
