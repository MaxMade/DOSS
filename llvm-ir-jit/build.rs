use std::env;

fn main() {
    // Rerun build script, if TARGET_BITCODE environment variables has changed
    println!("cargo::rerun-if-env-changed=TARGET_BITCODE");

    // Check if thread_local environment variable exists
    let _ = match env::var("TARGET_BITCODE") {
        Ok(target_bitcode) => target_bitcode,
        Err(_) => {
            // Nothing to do here; just return to regular build process
            return;
        }
    };
}
