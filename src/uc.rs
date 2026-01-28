pub struct ControlUnit {
	ir: u32,
	zero: bool,
	carry: bool,
}

#[repr(u8)]
pub enum Opcode {
	Halt = 0,
	Add = 1,
	Sub = 2,
	Load = 3,
	Store = 4,
	Jump = 5,
	Error = 10,
}

impl ControlUnit {
	pub fn new() -> Self {
		Self {
			ir: 0,
			zero: false,
			carry: false,
		}
	}

	pub fn load_instruction(&mut self, instr: u32) {
		self.ir = instr;
	}

	pub fn get_opcode(&self) -> u8 {
		let opcode = (self.ir >> 24) & 0xFF;
		opcode as u8
	}

	pub fn get_operation(&self, opcode: u8) -> Opcode {
		match opcode {
			0x00 => Opcode::Halt,
			0x01 => Opcode::Add,
			0x02 => Opcode::Sub,
			0x03 => Opcode::Load,
			0x04 => Opcode::Store,
			0x05 => Opcode::Jump,
			_ => Opcode::Error,
		}
	}

	pub fn get_register(&self, register: u8) -> u8 {
		let opcode = (self.ir >> register) & 0xFF;
		opcode as u8
	}
}