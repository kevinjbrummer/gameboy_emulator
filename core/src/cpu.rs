use crate::bus::Bus;

pub struct Cpu {
    pub a: u8,
    pub b: u8,
    pub c: u8,
    pub d: u8,
    pub e: u8,
    pub h: u8,
    pub l: u8,
    pub sp: u16,
    pub pc: u16,
    pub f: u8,
    pub ime: bool,
}

impl Cpu {
    pub fn new() -> Self {
        Cpu {
            a: 0,
            b: 0,
            c: 0,
            d: 0,
            e: 0,
            h: 0,
            l: 0,
            sp: 0xFFFE,
            pc: 0x0100,
            f: 0,
            ime: false,
        }
    }

    pub fn get_zero_flag(&self) -> bool {
        self.f & 0x80 != 0
    }

    pub fn set_zero_flag(&mut self, val: bool) {
        if val { self.f |= 0x80 } else { self.f &= !0x80 }
    }

    pub fn get_subtract_flag(&self) -> bool {
        self.f & 0x40 != 0
    }

    pub fn set_half_carry_flag(&mut self, val: bool) {
        if val { self.f |= 0x20 } else { self.f &= !0x20 }
    }

    pub fn get_half_carry_flag(&self) -> bool {
        self.f & 0x20 != 0
    }

    pub fn set_carry_flag(&mut self, val: bool) {
        if val { self.f |= 0x10 } else { self.f &= !0x10 }
    }

    pub fn get_carry_flag(&self) -> bool {
        self.f & 0x10 != 0
    }

    pub fn set_flags(&mut self, z: bool, n: bool, h: bool, c: bool) {
        self.set_zero_flag(z);
        self.set_subtract_flag(n);
        self.set_half_carry_flag(h);
        self.set_carry_flag(c);
    }

    pub fn set_subtract_flag(&mut self, val: bool) {
        if val { self.f |= 0x40 } else { self.f &= !0x40 }
    }

    pub fn step(&mut self, bus: &mut Bus) -> u32 {
        let opcode = self.fetch(bus);
        self.execute(opcode, bus)
    }

    pub fn fetch(&mut self, bus: &Bus) -> u8 {
        let byte = bus.read(self.pc);
        self.pc += 1;
        byte
    }

    pub fn push(&mut self, bus: &mut Bus, hi: u8, lo: u8) {
        self.sp = self.sp.wrapping_sub(1);
        bus.write(self.sp, hi);
        self.sp = self.sp.wrapping_sub(1);
        bus.write(self.sp, lo);
    }

    pub fn pop(&mut self, bus: &Bus) -> u16 {
        let lo = bus.read(self.sp);
        self.sp = self.sp.wrapping_add(1);
        let hi = bus.read(self.sp);
        self.sp = self.sp.wrapping_add(1);

        Cpu::get_pair(hi, lo)
    }

    pub fn call(&mut self, addr: u16, bus: &mut Bus) {
        self.sp = self.sp.wrapping_sub(1);
        bus.write(self.sp, (self.pc >> 8) as u8);
        self.sp = self.sp.wrapping_sub(1);
        bus.write(self.sp, self.pc as u8);
        self.pc = addr;
    }

    fn call_if(&mut self, condition: bool, addr: u16, bus: &mut Bus) -> u32 {
        if condition {
            self.call(addr, bus);
            24
        } else {
            12
        }
    }

    pub fn jmp(&mut self, addr: u16) {
        self.pc = addr;
    }

    pub fn jmp_if(&mut self, condition: bool, addr: u16) -> u32 {
        if condition {
            self.pc = addr;
            16
        } else {
            12
        }
    }

    pub fn jr(&mut self, offset: u8) {
        let offset = offset as i8 as i16;
        self.pc = ((self.pc as i16) + offset) as u16;
    }

    pub fn jr_if(&mut self, condition: bool, offset: u8) -> u32 {
        if condition {
            let offset = offset as i8 as i16;
            self.pc = ((self.pc as i16) + offset) as u16;
            12
        } else {
            8
        }
    }

    pub fn ret_if(&mut self, condition: bool, bus: &Bus) -> u32 {
        if condition {
            let lo = bus.read(self.sp);
            self.sp = self.sp.wrapping_add(1);
            let hi = bus.read(self.sp);
            self.sp = self.sp.wrapping_add(1);
            self.pc = ((hi as u16) << 8) | (lo as u16);
            20
        } else {
            8
        }
    }

    pub fn ret(&mut self, bus: &Bus) {
        let lo = bus.read(self.sp);
        self.sp = self.sp.wrapping_add(1);
        let hi = bus.read(self.sp);
        self.sp = self.sp.wrapping_add(1);
        self.pc = ((hi as u16) << 8) | (lo as u16);
    }

    pub fn fetch16(&mut self, bus: &Bus) -> u16 {
        let lo = self.fetch(bus) as u16;
        let hi = self.fetch(bus) as u16;
        (hi << 8) | lo
    }

    pub fn get_pair(hi: u8, lo: u8) -> u16 {
        ((hi as u16) << 8) | (lo as u16)
    }

    pub fn set_pair(hi: &mut u8, lo: &mut u8, val: u16) {
        *hi = (val >> 8) as u8;
        *lo = (val & 0xFF) as u8;
    }

    pub fn load_r8_hl<F>(&mut self, bus: &Bus, mut set: F)
    where
        F: FnMut(&mut Cpu, u8),
    {
        let addr = ((self.h as u16) << 8) | (self.l as u16);
        set(self, bus.read(addr));
    }

    pub fn load_r16_d16<F>(&mut self, bus: &Bus, mut set: F)
    where
        F: FnMut(&mut Cpu, u16),
    {
        let val = self.fetch16(bus);
        set(self, val);
    }

    pub fn alu_add(&mut self, val: u8) {
        let result = self.a as u16 + val as u16;

        self.set_flags(
            result as u8 == 0,
            false,
            (self.a & 0x0F) + (val & 0x0F) > 0x0F,
            result > 0xFF,
        );

        self.a = result as u8;
    }

    pub fn alu_adc(&mut self, val: u8) {
        let carry = self.get_carry_flag() as u8;
        let result = self.a as u16 + val as u16 + carry as u16;

        self.set_flags(
            result as u8 == 0,
            false,
            (self.a & 0x0F) + (val & 0x0F) + carry > 0x0F,
            result > 0xFF,
        );

        self.a = result as u8;
    }

    pub fn alu_sub(&mut self, val: u8) {
        let result = (self.a as u16).wrapping_sub(val as u16);

        self.set_flags(
            result as u8 == 0,
            true,
            (self.a & 0x0F) < (val & 0x0F),
            self.a < val,
        );

        self.a = result as u8;
    }

    pub fn alu_and(&mut self, val: u8) {
        let result = self.a & val;
        self.set_flags(result == 0, false, true, false);
        self.a = result;
    }

    pub fn alu_or(&mut self, val: u8) {
        let result = self.a | val;

        self.set_flags(result == 0, false, false, false);
        self.a = result;
    }

    pub fn alu_xor(&mut self, val: u8) {
        let result = self.a ^ val;

        self.set_flags(result == 0, false, false, false);
        self.a = result;
    }

    pub fn incr8(&mut self, val: u8) -> u8 {
        let result = val.wrapping_add(1);

        self.set_zero_flag(result == 0);
        self.set_subtract_flag(false);
        self.set_half_carry_flag((val & 0xF) + 1 > 0x0F);

        result
    }

    pub fn dec8(&mut self, val: u8) -> u8 {
        let result = val.wrapping_sub(1);

        self.set_zero_flag(result == 0);
        self.set_subtract_flag(true);
        self.set_half_carry_flag((val & 0x0F) == 0);

        result
    }

    pub fn incr16(hi: &mut u8, lo: &mut u8) {
        let result = (((*hi as u16) << 8) | (*lo as u16)).wrapping_add(1);
        *hi = (result >> 8) as u8;
        *lo = (result & 0x00FF) as u8;
    }

    pub fn dec16(hi: &mut u8, lo: &mut u8) {
        let result = (((*hi as u16) << 8) | (*lo as u16)).wrapping_sub(1);
        *hi = (result >> 8) as u8;
        *lo = (result & 0x00FF) as u8;
    }

    pub fn rst(&mut self, addr: u16, bus: &mut Bus) -> u32 {
        self.push(bus, (self.pc >> 8) as u8, (self.pc & 0x00FF) as u8);
        self.pc = addr;
        16
    }

    pub fn cp_d8(&mut self, reg: u8, val: u8) {
        let result = reg.wrapping_sub(val);
        self.set_flags(result == 0, true, (reg & 0x0F) < (val & 0x0F), reg < val);
    }

    pub fn rra(&mut self) {
        let old_a = self.a;
        let old_carry = self.get_carry_flag() as u8;

        let new_carry = (old_a & 0x01) != 0;
        let result = (old_carry << 7) | (old_a >> 1);

        self.a = result;
        self.set_flags(false, false, false, new_carry);
    }

    pub fn execute(&mut self, opcode: u8, bus: &mut Bus) -> u32 {
        match opcode {
            0x00 => 4,
            0x01 => {
                self.load_r16_d16(bus, |cpu, val| Cpu::set_pair(&mut cpu.b, &mut cpu.c, val));
                12
            }
            0x02 => {
                let addr = Cpu::get_pair(self.b, self.c);
                bus.write(addr, self.a);
                8
            }
            0x03 => {
                Cpu::incr16(&mut self.b, &mut self.c);
                8
            }
            0x05 => {
                self.b = self.dec8(self.b);
                4
            }
            0x06 => {
                self.b = self.fetch(bus);
                8
            }
            0x18 => {
                let offset = self.fetch(bus);
                self.jr(offset);
                12
            }
            0x0D => {
                self.c = self.dec8(self.c);
                4
            }
            0x0E => {
                self.c = self.fetch(bus);
                8
            }
            0x11 => {
                self.load_r16_d16(bus, |cpu, v| Cpu::set_pair(&mut cpu.d, &mut cpu.e, v));
                12
            }
            0x12 => {
                let addr = Cpu::get_pair(self.d, self.e);
                bus.write(addr, self.a);
                8
            }
            0x13 => {
                Cpu::incr16(&mut self.d, &mut self.e);
                8
            }
            0x14 => {
                self.d = self.incr8(self.d);
                4
            }
            0x1A => {
                let addr = Cpu::get_pair(self.d, self.e);
                self.a = bus.read(addr);
                8
            }
            0x1B => {
                Cpu::dec16(&mut self.d, &mut self.e);
                8
            }
            0x1C => {
                self.e = self.incr8(self.e);
                4
            }
            0x1F => {
                self.rra();
                4
            }
            0x20 => {
                let offset = self.fetch(bus);
                self.jr_if(!self.get_zero_flag(), offset)
            }
            0x21 => {
                self.load_r16_d16(bus, |cpu, v| Cpu::set_pair(&mut cpu.h, &mut cpu.l, v));
                12
            }
            0x22 => {
                let addr = Cpu::get_pair(self.h, self.l);
                bus.write(addr, self.a);
                Cpu::incr16(&mut self.h, &mut self.l);
                8
            }
            0x23 => {
                Cpu::incr16(&mut self.h, &mut self.l);
                8
            }
            0x24 => {
                self.h = self.incr8(self.h);
                4
            }
            0x26 => {
                self.h = self.fetch(bus);
                8
            }
            0x28 => {
                let offset = self.fetch(bus);
                self.jr_if(self.get_zero_flag(), offset)
            }
            0x2A => {
                self.load_r8_hl(bus, |cpu, v| cpu.a = v);
                Cpu::incr16(&mut self.h, &mut self.l);
                8
            }
            0x2C => {
                self.l = self.incr8(self.l);
                4
            }
            0x2D => {
                self.l = self.dec8(self.l);
                4
            }
            0x30 => {
                let offset = self.fetch(bus);
                self.jr_if(!self.get_carry_flag(), offset)
            }
            0x31 => {
                self.sp = self.fetch16(bus);
                12
            }
            0x32 => {
                let addr = Cpu::get_pair(self.h, self.l);
                bus.write(addr, self.a);
                Cpu::dec16(&mut self.h, &mut self.l);
                8
            }
            0x35 => {
                let addr = Cpu::get_pair(self.h, self.l);
                let val = bus.read(addr);
                let val = self.dec8(val);
                bus.write(addr, val);
                12
            }
            0x3D => {
                self.a = self.dec8(self.a);
                4
            }
            0x3E => {
                let val = self.fetch(bus);
                self.a = val;
                8
            }
            0x46 => {
                let addr = Cpu::get_pair(self.h, self.l);
                self.b = bus.read(addr);
                8
            }
            0x47 => {
                self.b = self.a;
                4
            }
            0x4E => {
                let addr = Cpu::get_pair(self.h, self.l);
                self.c = bus.read(addr);
                8
            }
            0x56 => {
                let addr = Cpu::get_pair(self.h, self.l);
                self.d = bus.read(addr);
                8
            }
            0x66 => {
                self.load_r8_hl(bus, |cpu, v| cpu.h = v);
                8
            }
            0x6E => {
                let addr = Cpu::get_pair(self.h, self.l);
                self.l = bus.read(addr);
                8
            }
            0x77 => {
                let addr = Cpu::get_pair(self.h, self.l);
                bus.write(addr, self.a);
                8
            }
            0x78 => {
                self.a = self.b;
                4
            }
            0x7C => {
                self.a = self.h;
                4
            }
            0x7D => {
                self.a = self.l;
                4
            }
            0xA9 => {
                self.alu_xor(self.c);
                4
            }
            0xAE => {
                let addr = Cpu::get_pair(self.h, self.l);
                let val = bus.read(addr);
                self.alu_xor(val);
                8
            }
            0xB1 => {
                self.alu_or(self.c);
                4
            }
            0xB6 => {
                let val = bus.read(Cpu::get_pair(self.h, self.l));
                self.alu_or(val);
                8
            }
            0xB7 => {
                self.alu_or(self.a);
                4
            }
            0xC1 => {
                let val = self.pop(bus);
                Cpu::set_pair(&mut self.b, &mut self.c, val);
                12
            }
            0xC3 => {
                let addr = self.fetch16(bus);
                self.jmp(addr);
                16
            }
            0xC4 => {
                let addr = self.fetch16(bus);
                self.call_if(!self.get_zero_flag(), addr, bus)
            }
            0xC5 => {
                self.push(bus, self.b, self.c);
                16
            }
            0xC6 => {
                let val = self.fetch(bus);
                self.alu_add(val);
                8
            }
            0xC8 => self.ret_if(self.get_zero_flag(), bus),
            0xC9 => {
                self.ret(bus);
                16
            }
            0xCB => {
                let cb_opcode = self.fetch(bus);
                self.execute_cb(cb_opcode, bus)
            }
            0xCD => {
                let addr = self.fetch16(bus);
                self.call(addr, bus);
                24
            }
            0xCE => {
                let val = self.fetch(bus);
                self.alu_adc(val);
                8
            }
            0xD0 => self.ret_if(!self.get_carry_flag(), bus),
            0xD5 => {
                self.push(bus, self.d, self.e);
                16
            }
            0xD6 => {
                let val = self.fetch(bus);
                self.alu_sub(val);
                8
            }
            0xE0 => {
                let addr = 0xFF00 | (self.fetch(bus) as u16);
                bus.write(addr, self.a);
                12
            }
            0xE1 => {
                let val = self.pop(bus);
                Cpu::set_pair(&mut self.b, &mut self.c, val);
                12
            }
            0xE4 => 4,
            0xE5 => {
                self.push(bus, self.h, self.l);
                16
            }
            0xE6 => {
                let val = self.fetch(bus);
                self.alu_and(val);
                8
            }
            0xE9 => {
                let addr = Cpu::get_pair(self.h, self.l);
                self.jmp(addr);
                4
            }
            0xEA => {
                let addr = self.fetch16(bus);
                bus.write(addr, self.a);
                16
            }
            0xF0 => {
                let addr = 0xFF00 | (self.fetch(bus) as u16);
                self.a = bus.read(addr);
                12
            }
            0xF1 => {
                let val = self.pop(bus);
                Cpu::set_pair(&mut self.a, &mut self.f, val);
                self.f &= 0xF0;
                12
            }
            0xF3 => {
                self.ime = false;
                4
            }
            0xF5 => {
                self.push(bus, self.a, self.f);
                16
            }
            0xFA => {
                let addr = self.fetch16(bus);
                self.a = bus.read(addr);
                16
            }
            0xFE => {
                let val = self.fetch(bus);
                self.cp_d8(self.a, val);
                8
            }
            0xFF => self.rst(0x0038, bus),
            _ => panic!("opcode 0x{:02X} not implemented", opcode),
        }
    }
    pub fn execute_cb(&mut self, opcode: u8, bus: &mut Bus) -> u32 {
        match opcode {
            0x38 => {}
            _ => panic!("CB opcode 0x{:02X} not implemented", opcode),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cpu_initial_state() {
        let cpu = Cpu::new();
        assert_eq!(cpu.pc, 0x0100);
        assert_eq!(cpu.sp, 0xFFFE);
        assert_eq!(cpu.a, 0);
        assert_eq!(cpu.b, 0);
        assert_eq!(cpu.c, 0);
        assert_eq!(cpu.d, 0);
        assert_eq!(cpu.e, 0);
        assert_eq!(cpu.h, 0);
        assert_eq!(cpu.l, 0);
        assert_eq!(cpu.f, 0);
    }

    #[test]
    fn test_zero_flag() {
        let mut cpu = Cpu::new();
        assert!(!cpu.get_zero_flag());
        cpu.set_zero_flag(true);
        assert!(cpu.get_zero_flag());
        cpu.set_zero_flag(false);
        assert!(!cpu.get_zero_flag());
    }

    #[test]
    fn test_subtract_flag() {
        let mut cpu = Cpu::new();
        assert!(!cpu.get_subtract_flag());
        cpu.set_subtract_flag(true);
        assert!(cpu.get_subtract_flag());
        cpu.set_subtract_flag(false);
        assert!(!cpu.get_subtract_flag());
    }
}
