#![no_main]

use korsosql_translate::run_spedescript;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(source) = std::str::from_utf8(data) else {
        return;
    };
    if let Ok(run) = run_spedescript(source) {
        assert!(run.exit_code == 0 || run.exit_code == 1);
        assert!(run.output.len() <= 16 * 1024 + 64);
    }
});
