pub struct Alu;

impl Alu {
	pub fn add(&self, num1: u8, num2: u8) -> u8 {
		num1 + num2
	}

	pub fn substract(&self, num1: u8, num2: u8) -> u8 {
		num1 - num2
	}

	pub fn increment_reg(&self, num: &mut u8) {
		*num += 1;
	}

	pub fn increment_pc(&self, pc: &mut u32) {
		*pc += 1;
	}
}