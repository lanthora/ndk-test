#[unsafe(no_mangle)]
pub extern "C" fn add(left: u64, right: u64) -> u64 {
    ndk_test::add(left, right)
}
