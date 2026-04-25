pub struct Bus {
    rom: Vec<u8>,
    wram: [u8; 0x2000],
    hram: [u8; 0x7F],
    ie: u8,

    // For Debugging
    serial_data: u8,
    pub serial_output: Vec<u8>,
}

impl Bus {
    pub fn new() -> Self {
        Bus {
            rom: vec![0; 0x8000],
            wram: [0; 0x2000],
            hram: [0; 0x7F],
            ie: 0,
            serial_data: 0,
            serial_output: Vec::new(),
        }
    }

    pub fn load_rom(&mut self, data: Vec<u8>) {
        self.rom = data;
    }

    pub fn read(&self, addr: u16) -> u8 {
        match addr {
            // cartridge ROM
            0x0000..=0x7FFF => self.rom[addr as usize],
            // work RAM
            0xC000..=0xDFFF => self.wram[(addr - 0xC000) as usize],
            // echo RAM - mirror of WRAM
            0xE000..=0xFDFF => self.wram[(addr - 0xE000) as usize],
            // high RAM
            0xFF80..=0xFFFE => self.hram[(addr - 0xFF80) as usize],
            // interrupt enable
            0xFFFF => self.ie,
            // everything else returns 0xFF on real hardware
            _ => 0xFF,
        }
    }

    pub fn write(&mut self, addr: u16, val: u8) {
        match addr {
            // ROM is read only -- ignore writes
            0x0000..=0x7FFF => {}
            // work RAM
            0xC000..=0xDFFF => self.wram[(addr - 0xC000) as usize] = val,
            // echo RAM
            0xE000..=0xFDFF => self.wram[(addr - 0xE000) as usize] = val,
            // high RAM
            0xFF80..=0xFFFE => self.hram[(addr - 0xFF80) as usize] = val,
            // interrupt enable
            0xFFFF => self.ie = val,
            // serial port -- used for debugging
            0xFF01 => self.serial_data = val,
            0xFF02 => {
                if val == 0x81 {
                    self.serial_output.push(self.serial_data);
                }
            }
            // ignore everything else for now
            _ => {}
        }
    }

    // read two bytes as little endian u16
    pub fn read16(&self, addr: u16) -> u16 {
        let lo = self.read(addr) as u16;
        let hi = self.read(addr + 1) as u16;
        (hi << 8) | lo
    }

    // write two bytes as little endian u16
    pub fn write16(&mut self, addr: u16, val: u16) {
        self.write(addr, val as u8);
        self.write(addr + 1, (val >> 8) as u8);
    }

    // serial output as string for Debugging
    pub fn serial_output_string(&self) -> String {
        String::from_utf8_lossy(&self.serial_output).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // -----Basic read/write-----
    #[test]
    fn test_wram_read_write() {
        let mut bus = Bus::new();
        bus.write(0xC000, 0x42);
        assert_eq!(bus.read(0xC000), 0x42);
    }

    #[test]
    fn test_hram_read_write() {
        let mut bus = Bus::new();
        bus.write(0xFF80, 0x42);
        assert_eq!(bus.read(0xFF80), 0x42)
    }

    #[test]
    fn test_ie_read_write() {
        let mut bus = Bus::new();
        bus.write(0xFFFF, 0x42);
        assert_eq!(bus.read(0xFFFF), 0x42);
    }

    // ----- ROM -----
    #[test]
    fn test_rom_read() {
        let mut bus = Bus::new();
        let mut rom = vec![0u8; 0x8000];
        rom[0x0100] = 0x42;
        bus.load_rom(rom);
        assert_eq!(bus.read(0x0100), 0x42);
    }

    #[test]
    fn test_rom_write_ignored() {
        let mut bus = Bus::new();
        bus.load_rom(vec![0u8; 0x8000]);
        bus.write(0x0100, 0x42);
        assert_eq!(bus.read(0x0100), 0x00);
    }

    // ----- Echo RAM -----
    #[test]
    fn test_echo_ram_mirrors_wram() {
        let mut bus = Bus::new();
        bus.write(0xC000, 0x42);
        assert_eq!(bus.read(0xC000), 0x42);
    }

    // ----- 16 bit -----
    #[test]
    fn test_read16_little_endian() {
        let mut bus = Bus::new();
        bus.write(0xC000, 0x34); // low byte
        bus.write(0xC001, 0x12); // high byte
        assert_eq!(bus.read16(0xC000), 0x1234);
    }

    #[test]
    fn test_write16_little_endian() {
        let mut bus = Bus::new();
        bus.write16(0xC000, 0x1234);
        assert_eq!(bus.read(0xC000), 0x34);
        assert_eq!(bus.read(0xC001), 0x12);
    }

    // ----- unmapped read -----
    #[test]
    fn test_unmapped_read_returns_0xff() {
        let bus = Bus::new();
        assert_eq!(bus.read(0xFEA0), 0xFF);
    }

    // ----- serail port -----
    #[test]
    fn test_serial_captures_output() {
        let mut bus = Bus::new();
        bus.write(0xFF01, b'H');
        bus.write(0xFF02, 0x81);
        bus.write(0xFF01, b'i');
        bus.write(0xFF02, 0x81);
        assert_eq!(bus.serial_output_string(), "Hi");
    }
}
