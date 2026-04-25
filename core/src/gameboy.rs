use crate::bus::Bus;
use crate::cpu::Cpu;

pub struct GameBoy {
    cpu: Cpu,
    bus: Bus,
}

impl GameBoy {
    pub fn new() -> Self {
        GameBoy {
            cpu: Cpu::new(),
            bus: Bus::new(),
        }
    }

    pub fn load_rom(&mut self, data: Vec<u8>) {
        self.bus.load_rom(data);
    }

    pub fn step(&mut self) -> u32 {
        self.cpu.step(&mut self.bus)
    }

    pub fn run_for(&mut self, cycles: u64) {
        let mut elapsed = 0u64;
        while elapsed < cycles {
            elapsed += self.step() as u64;
        }
    }

    pub fn serial_output(&self) -> String {
        self.bus.serial_output_string()
    }
}
