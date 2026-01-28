pub struct Memory {
	memory: [u32; 1024],
}

impl Memory {
	pub fn new() -> Self {
		Self {
			memory: [0; 1024],
		}
	}

	pub fn read(&self, index: usize) -> u32 {
		self.memory[index]
	}

	pub fn write(&mut self, index: usize, instr: u32) {
		self.memory[index] = instr;
	}
}