/// Initilize (optional) logging for tests
#[cfg(test)]
pub fn init() {
    let _ = env_logger::builder().is_test(true).try_init();
}
