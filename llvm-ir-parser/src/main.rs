mod bitreader;
mod codes;
mod error;

use env_logger;
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} BITCODE-FILE", args[0]);
        process::exit(1);
    }

    /* Initialize enviroment logger */
    env_logger::init();

    /* Read bitcode file */
    let bitcode = match std::fs::read(&args[1]) {
        Ok(bitcode) => bitcode,
        Err(error) => {
            eprintln!("{}", error);
            process::exit(1);
        }
    };

    /* Create bitstream reader */
    let mut bitreader = bitreader::BitReader::new(bitcode);
}
