use crate::alu::Alu;
use crate::uc::{ControlUnit, Opcode};
use crate::memory::{self, Memory};

pub struct Cpu {
	// Objects
	alu: Alu,
	uc: ControlUnit,
	memory: Memory,

	// Registers
	mar: u32,
	mdr: u32,
	pc: u32,
	acc: u8,
	acc_: u8,
	registers: [u8; 2],
	stack: Vec<u8>,
	count: usize,
}

impl Cpu {
	pub fn new() -> Self {
		Self {
			alu: Alu,
			uc: ControlUnit::new(),
			memory: Memory::new(),
			mar: 0,
			mdr: 0,
			pc: 0,
			acc: 0,
			acc_: 0,
			registers: [0; 2],
			stack: Vec::new(),
			count: 0,
		}
	}

	pub fn put_instruction(&mut self, instr: u32) {
		self.memory.write(self.count, instr);
		self.count += 1;
	}

	// Fetch
	fn fetch(&mut self) {
		self.mar = self.pc;
		let value: u32 = self.memory.read(self.mar as usize);
		self.mdr = value;
		self.uc.load_instruction(self.mdr);
	}

	// Decode 
	fn decode(&mut self) -> Opcode {
		let opcode = self.uc.get_opcode();
		let opcode = self.uc.get_operation(opcode);
		opcode
	}

	// Execute
	fn execute(&mut self, opcode: Opcode) {
		match opcode {
			Opcode::Halt => {

			},

			// 3 Registers
			Opcode::Add | Opcode::Sub => {
				let reg1 = self.uc.get_register(16);
				let reg2 = self.uc.get_register(8);
				let reg3 = self.uc.get_register(0);
			},

			// 2 Registers
			Opcode::Load | Opcode::Store => {

			},
			Opcode::Jump => {

			},
			_ => {

			},
		}
		self.alu.increment_pc(&mut self.pc);
	}

	// Run 
	pub fn run(&mut self) {
		self.fetch();
		let opcode = self.decode();
		self.execute(opcode);
	}

	fn xac(&mut self) {
		let value = self.acc;
		self.acc = self.acc_;
		self.acc_ = value;
	}

}