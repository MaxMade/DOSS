mod bitcode;
mod codes;
mod error;

use env_logger;
use std::env;
use std::process;

fn main() -> Result<process::ExitCode, error::JitError> {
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
            eprintln!("Unable to read bitcode file: {}", error);
            return Ok(process::ExitCode::from(1));
        }
    };

    /* Create bitcode reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(bitcode);

    /* Create bitcode abstraction */
    let bitcode = match bitcode::bitcode::Bitcode::new(&mut bitreader) {
        Ok(bitcode) => bitcode,
        Err(error) => {
            eprintln!("Unable to create module from bitcode reader: {}", error);
            return Err(error);
        }
    };

    let exit_status = 0;
    Ok(process::ExitCode::from(exit_status))
}
