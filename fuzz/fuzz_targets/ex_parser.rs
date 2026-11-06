#![no_main]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data) {
        if let Ok(commands) = rv_ex::parse_line(text) {
            for command in commands {
                assert!(
                    rv_ex::COMMANDS
                        .iter()
                        .any(|definition| definition.name == command.command.name)
                );
                if let rv_ex::RangeSpec::Addresses {
                    addresses,
                    separators,
                } = command.range
                {
                    assert_eq!(addresses.len(), separators.len() + 1);
                }
            }
        }
        let _ = rv_ex::parse_address(text);
    }
});
