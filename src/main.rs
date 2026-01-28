use cpu::Cpu;

mod uc;
mod alu;
mod cpu;
mod memory;

fn main() {
    let mut cpu = Cpu::new();
    cpu.put_instruction(0x1112);
    cpu.run();
}
