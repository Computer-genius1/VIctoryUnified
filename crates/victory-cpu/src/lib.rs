//! A platform-independent x86-64 interpreter prototype for the ARM64 port.
//!
//! This is intentionally a small, fail-closed instruction subset. RIP is an
//! offset into a bounded code slice; guest virtual memory, privilege levels,
//! exceptions, SIMD, and the Xbox ABI are not implemented here.

use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Register {
    Rax = 0, Rcx = 1, Rdx = 2, Rbx = 3,
    Rsp = 4, Rbp = 5, Rsi = 6, Rdi = 7,
    R8 = 8, R9 = 9, R10 = 10, R11 = 11,
    R12 = 12, R13 = 13, R14 = 14, R15 = 15,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperandWidth { Bits32, Bits64 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    Nop,
    MoveImmediate64 { register: Register, value: u64 },
    AddAccumulatorImmediate { width: OperandWidth, value: u64 },
    XorAccumulator { width: OperandWidth },
    JumpRelative8 { displacement: i8 },
    JumpRelative32 { displacement: i32 },
    JumpIfZeroRelative8 { displacement: i8 },
    JumpIfNotZeroRelative8 { displacement: i8 },
    Return,
    Breakpoint,
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum CpuError {
    #[error("instruction pointer is outside the supplied code buffer")]
    InstructionPointerOutOfRange,
    #[error("truncated instruction")]
    TruncatedInstruction,
    #[error("unsupported x86-64 opcode or encoding")]
    UnsupportedInstruction,
    #[error("instruction pointer arithmetic overflow")]
    InstructionPointerOverflow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CpuState {
    pub registers: [u64; 16],
    pub rip: u64,
    pub zero_flag: bool,
    pub sign_flag: bool,
    pub carry_flag: bool,
    pub overflow_flag: bool,
    pub parity_flag: bool,
}

impl Default for CpuState {
    fn default() -> Self {
        Self {
            registers: [0; 16], rip: 0, zero_flag: false, sign_flag: false,
            carry_flag: false, overflow_flag: false, parity_flag: false,
        }
    }
}

impl CpuState {
    pub fn register(&self, register: Register) -> u64 {
        self.registers[register as usize]
    }

    pub fn set_register(&mut self, register: Register, value: u64) {
        self.registers[register as usize] = value;
    }

    /// Execute at most `instruction_budget` instructions.
    ///
    /// The budget is mandatory so malformed guest control flow cannot trap the
    /// host in an unbounded interpreter loop. RIP remains relative to `code`.
    pub fn run(&mut self, code: &[u8], instruction_budget: u64) -> Result<RunOutcome, CpuError> {
        let mut executed = 0;
        while executed < instruction_budget {
            match self.step(code)? {
                StepOutcome::Executed { .. } => executed += 1,
                StepOutcome::Returned => return Ok(RunOutcome { executed, stop: StopReason::Returned }),
                StepOutcome::Breakpoint => return Ok(RunOutcome { executed, stop: StopReason::Breakpoint }),
            }
        }
        Ok(RunOutcome { executed, stop: StopReason::InstructionBudgetExhausted })
    }

    /// Execute one instruction from a bounded byte slice.
    pub fn step(&mut self, code: &[u8]) -> Result<StepOutcome, CpuError> {
        let start = usize::try_from(self.rip).map_err(|_| CpuError::InstructionPointerOutOfRange)?;
        let bytes = code.get(start..).ok_or(CpuError::InstructionPointerOutOfRange)?;
        let (instruction, length) = decode(bytes)?;
        let next = self.rip.checked_add(length as u64).ok_or(CpuError::InstructionPointerOverflow)?;

        match instruction {
            Instruction::Nop => self.rip = next,
            Instruction::MoveImmediate64 { register, value } => {
                self.set_register(register, value);
                self.rip = next;
            }
            Instruction::AddAccumulatorImmediate { width, value } => {
                let (lhs, result, carry, overflow, sign_bit) = match width {
                    OperandWidth::Bits32 => {
                        let lhs = self.register(Register::Rax) as u32;
                        let rhs = value as u32;
                        let wide = (lhs as u64) + (rhs as u64);
                        let result = wide as u32;
                        let overflow = ((!(lhs ^ rhs) & (lhs ^ result)) >> 31) != 0;
                        (lhs as u64, result as u64, wide > u32::MAX as u64, overflow, (result >> 31) != 0)
                    }
                    OperandWidth::Bits64 => {
                        let lhs = self.register(Register::Rax);
                        let result = lhs.wrapping_add(value);
                        let carry = result < lhs;
                        let overflow = ((!(lhs ^ value) & (lhs ^ result)) >> 63) != 0;
                        (lhs, result, carry, overflow, (result as i64) < 0)
                    }
                };
                let _ = lhs;
                self.set_register(Register::Rax, result);
                self.zero_flag = result == 0;
                self.sign_flag = sign_bit;
                self.carry_flag = carry;
                self.overflow_flag = overflow;
                self.parity_flag = (result as u8).count_ones().is_multiple_of(2);
                self.rip = next;
            }
            Instruction::XorAccumulator { width: _ } => {
                // A 32-bit GPR write zero-extends into the full 64-bit register.
                self.set_register(Register::Rax, 0);
                self.zero_flag = true;
                self.sign_flag = false;
                self.carry_flag = false;
                self.overflow_flag = false;
                self.parity_flag = true;
                self.rip = next;
            }
            Instruction::JumpRelative8 { displacement } => {
                self.rip = next.checked_add_signed(displacement as i64)
                    .ok_or(CpuError::InstructionPointerOverflow)?;
            }
            Instruction::JumpRelative32 { displacement } => {
                self.rip = next.checked_add_signed(displacement as i64)
                    .ok_or(CpuError::InstructionPointerOverflow)?;
            }
            Instruction::JumpIfZeroRelative8 { displacement } => {
                self.rip = if self.zero_flag {
                    next.checked_add_signed(displacement as i64).ok_or(CpuError::InstructionPointerOverflow)?
                } else { next };
            }
            Instruction::JumpIfNotZeroRelative8 { displacement } => {
                self.rip = if !self.zero_flag {
                    next.checked_add_signed(displacement as i64).ok_or(CpuError::InstructionPointerOverflow)?
                } else { next };
            }
            Instruction::Return => return Ok(StepOutcome::Returned),
            Instruction::Breakpoint => return Ok(StepOutcome::Breakpoint),
        }
        Ok(StepOutcome::Executed { instruction, length })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepOutcome {
    Executed { instruction: Instruction, length: usize },
    Returned,
    Breakpoint,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopReason {
    Returned,
    Breakpoint,
    InstructionBudgetExhausted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunOutcome {
    pub executed: u64,
    pub stop: StopReason,
}

pub fn decode(bytes: &[u8]) -> Result<(Instruction, usize), CpuError> {
    let opcode = *bytes.first().ok_or(CpuError::TruncatedInstruction)?;
    match opcode {
        0x90 => Ok((Instruction::Nop, 1)),
        0xC3 => Ok((Instruction::Return, 1)),
        0xCC => Ok((Instruction::Breakpoint, 1)),
        0xEB => Ok((Instruction::JumpRelative8 { displacement: read_i8(bytes, 1)? }, 2)),
        0x74 => Ok((Instruction::JumpIfZeroRelative8 { displacement: read_i8(bytes, 1)? }, 2)),
        0x75 => Ok((Instruction::JumpIfNotZeroRelative8 { displacement: read_i8(bytes, 1)? }, 2)),
        0xE9 => {
            let raw = bytes.get(1..5).ok_or(CpuError::TruncatedInstruction)?;
            let displacement = i32::from_le_bytes(raw.try_into().map_err(|_| CpuError::TruncatedInstruction)?);
            Ok((Instruction::JumpRelative32 { displacement }, 5))
        }
        0x31 if bytes.get(1) == Some(&0xC0) => Ok((Instruction::XorAccumulator { width: OperandWidth::Bits32 }, 2)),
        0x48 if bytes.get(1) == Some(&0x31) && bytes.get(2) == Some(&0xC0) => {
            Ok((Instruction::XorAccumulator { width: OperandWidth::Bits64 }, 3))
        }
        0x05 => {
            let raw = bytes.get(1..5).ok_or(CpuError::TruncatedInstruction)?;
            let value = u32::from_le_bytes(raw.try_into().map_err(|_| CpuError::TruncatedInstruction)?) as u64;
            Ok((Instruction::AddAccumulatorImmediate { width: OperandWidth::Bits32, value }, 5))
        }
        0x48 if bytes.get(1) == Some(&0x83) && bytes.get(2) == Some(&0xC0) => {
            let value = read_i8(bytes, 3)? as i64 as u64;
            Ok((Instruction::AddAccumulatorImmediate { width: OperandWidth::Bits64, value }, 4))
        }
        0x48..=0x49 if bytes.get(1).is_some_and(|b| (0xB8..=0xBF).contains(b)) => {
            let rex = opcode;
            let op = bytes[1];
            let imm = bytes.get(2..10).ok_or(CpuError::TruncatedInstruction)?;
            let value = u64::from_le_bytes(imm.try_into().map_err(|_| CpuError::TruncatedInstruction)?);
            let index = ((op - 0xB8) | ((rex & 1) << 3)) as usize;
            Ok((Instruction::MoveImmediate64 { register: register_from_index(index), value }, 10))
        }
        _ => Err(CpuError::UnsupportedInstruction),
    }
}

fn read_i8(bytes: &[u8], index: usize) -> Result<i8, CpuError> {
    bytes.get(index).copied().map(|value| value as i8).ok_or(CpuError::TruncatedInstruction)
}

fn register_from_index(index: usize) -> Register {
    const REGISTERS: [Register; 16] = [
        Register::Rax, Register::Rcx, Register::Rdx, Register::Rbx,
        Register::Rsp, Register::Rbp, Register::Rsi, Register::Rdi,
        Register::R8, Register::R9, Register::R10, Register::R11,
        Register::R12, Register::R13, Register::R14, Register::R15,
    ];
    REGISTERS[index]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mov_imm64_writes_extended_register() {
        let code = [0x49, 0xB8, 0x78, 0x56, 0x34, 0x12, 0, 0, 0, 0];
        let mut cpu = CpuState::default();
        cpu.step(&code).unwrap();
        assert_eq!(cpu.register(Register::R8), 0x1234_5678);
        assert_eq!(cpu.rip, 10);
    }

    #[test]
    fn add_64_sets_zero_and_carry() {
        let mut cpu = CpuState::default();
        cpu.set_register(Register::Rax, u64::MAX);
        cpu.step(&[0x48, 0x83, 0xC0, 1]).unwrap();
        assert_eq!(cpu.register(Register::Rax), 0);
        assert!(cpu.zero_flag);
        assert!(cpu.carry_flag);
        assert!(!cpu.sign_flag);
    }

    #[test]
    fn add_32_zero_extends_accumulator() {
        let mut cpu = CpuState::default();
        cpu.set_register(Register::Rax, 0xFFFF_FFFF_0000_0001);
        cpu.step(&[0x05, 1, 0, 0, 0]).unwrap();
        assert_eq!(cpu.register(Register::Rax), 2);
        assert!(!cpu.carry_flag);
    }

    #[test]
    fn xor_eax_eax_clears_register_and_arithmetic_flags() {
        let mut cpu = CpuState::default();
        cpu.set_register(Register::Rax, u64::MAX);
        cpu.carry_flag = true;
        cpu.overflow_flag = true;
        cpu.step(&[0x31, 0xC0]).unwrap();
        assert_eq!(cpu.register(Register::Rax), 0);
        assert!(cpu.zero_flag);
        assert!(!cpu.carry_flag);
        assert!(!cpu.overflow_flag);
        cpu.set_register(Register::Rax, u64::MAX);
        cpu.rip = 0;
        cpu.step(&[0x48, 0x31, 0xC0]).unwrap();
        assert_eq!(cpu.register(Register::Rax), 0);
    }

    #[test]
    fn conditional_jumps_obey_zero_flag() {
        let mut cpu = CpuState::default();
        cpu.zero_flag = true;
        cpu.step(&[0x74, 0x02, 0x90, 0x90, 0xC3]).unwrap();
        assert_eq!(cpu.rip, 4);
        cpu.zero_flag = false;
        cpu.rip = 0;
        cpu.step(&[0x74, 0x02, 0x90, 0x90, 0xC3]).unwrap();
        assert_eq!(cpu.rip, 2);
    }

    #[test]
    fn short_and_near_jumps_advance_from_next_instruction() {
        let mut cpu = CpuState::default();
        cpu.step(&[0xEB, 0x02, 0x90, 0x90, 0xC3]).unwrap();
        assert_eq!(cpu.rip, 4);
        cpu.rip = 0;
        cpu.step(&[0xE9, 0x02, 0, 0, 0, 0x90, 0x90, 0xC3]).unwrap();
        assert_eq!(cpu.rip, 7);
    }

    #[test]
    fn unsupported_and_truncated_encodings_fail_closed() {
        assert_eq!(decode(&[0x0F]), Err(CpuError::UnsupportedInstruction));
        assert_eq!(decode(&[0xEB]), Err(CpuError::TruncatedInstruction));
        assert_eq!(decode(&[]), Err(CpuError::TruncatedInstruction));
        assert_eq!(decode(&[0x48, 0xB8]), Err(CpuError::TruncatedInstruction));
    }

    #[test]
    fn run_respects_instruction_budget_for_loops() {
        let mut cpu = CpuState::default();
        let outcome = cpu.run(&[0xEB, 0xFE], 12).unwrap();
        assert_eq!(outcome, RunOutcome { executed: 12, stop: StopReason::InstructionBudgetExhausted });
        assert_eq!(cpu.rip, 0);
    }

    #[test]
    fn run_stops_on_return_and_counts_completed_instructions() {
        let mut cpu = CpuState::default();
        let outcome = cpu.run(&[0x90, 0x90, 0xC3], 10).unwrap();
        assert_eq!(outcome, RunOutcome { executed: 2, stop: StopReason::Returned });
        assert_eq!(cpu.rip, 2);
    }

    #[test]
    fn ret_and_int3_are_explicit_stop_conditions() {
        let mut cpu = CpuState::default();
        assert_eq!(cpu.step(&[0xC3]), Ok(StepOutcome::Returned));
        assert_eq!(cpu.step(&[0xCC]), Ok(StepOutcome::Breakpoint));
    }
}
