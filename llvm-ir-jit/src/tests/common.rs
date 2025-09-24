extern crate std;

use std::fs;
use std::io;
use std::io::BufRead;
use std::path::Path;
use std::string::String;
use std::vec::Vec;

/// Initilize (optional) logging for tests
pub fn init() {
    let _ = env_logger::builder().is_test(true).try_init();
}

/// Version of the input bitcode.
#[derive(Debug)]
pub enum Version {
    Default,
    Debug,
    Optimized,
}

/// Compare program output by comparing output lines.
#[allow(unused)]
pub fn compare_output_lines<'a, Iter: Iterator<Item = &'a String>>(
    expected_output: Iter,
    got_output: Iter,
) {
    let mut expected_output = expected_output;
    let mut got_output = got_output;

    loop {
        match (expected_output.next(), got_output.next()) {
            (None, None) => break,
            (None, Some(got_output)) => {
                panic!("Output was too long! (Did not expect \"{}\")", got_output)
            }
            (Some(expected_output), None) => {
                panic!("Output was too short! (Expected \"{}\")", expected_output)
            }
            (Some(expected_output), Some(got_output)) => assert_eq!(
                expected_output, got_output,
                "Output did not match: Expected \"{}\", Got \"{}\"!",
                expected_output, got_output
            ),
        }
    }
}

/// Compare program output by comparing output files (identified by [`Path`]s).
#[allow(unused)]
pub fn compare_output_files(expected_output_file: &Path, got_output_file: &Path) {
    let _ = std::fs::create_dir_all(expected_output_file.parent().unwrap());
    let _ = std::fs::create_dir_all(got_output_file.parent().unwrap());

    let expected_output_file = fs::OpenOptions::new()
        .write(true)
        .read(true)
        .create(true)
        .open(expected_output_file)
        .unwrap();
    let expected_output_file_reader = io::BufReader::new(expected_output_file);
    let expected_output: Vec<String> = expected_output_file_reader
        .lines()
        .map(|l| l.unwrap())
        .collect();

    let got_output_file = fs::OpenOptions::new()
        .write(true)
        .read(true)
        .create(true)
        .open(got_output_file)
        .unwrap();
    let got_output_file_reader = io::BufReader::new(got_output_file);
    let got_output: Vec<String> = got_output_file_reader.lines().map(|l| l.unwrap()).collect();

    compare_output_lines(expected_output.iter(), got_output.iter());
}
