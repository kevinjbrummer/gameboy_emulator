use gameboy_core::gameboy::GameBoy;

// ----- helper ------
fn run_blargg(rom: Vec<u8>) -> String {
    let mut gb = GameBoy::new();
    gb.load_rom(rom);

    for _ in 0..1_000_000 {
        gb.step();
        let output = gb.serial_output();
        if output.contains("Passed") || output.contains("Failed") {
            return output;
        }
    }

    format!("TIMEOUT - serial so far: {}", gb.serial_output())
}

fn assert_passed(rom: &[u8]) {
    let output = run_blargg(rom.to_vec());
    assert!(
        output.contains("Passed"),
        "/nExpected: Passed/nGot: /n{}/n",
        output
    );
}
// ----- tests -----
#[test]
fn test_01_special() {
    assert_passed(include_bytes!(
        "roms/blargg/gb-test-roms-master/cpu_instrs/individual/01-special.gb"
    ));
}
