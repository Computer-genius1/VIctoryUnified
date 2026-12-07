//! A deliberately small, platform-independent x86-64 interpreter foundation.
//!
//! This is not yet a complete Xbox CPU or ABI implementation. It provides a
//! testable decode/execute seam that can run identically on Windows and ARM64.
//! Unsupported instructions fail closed rather than being silently skipped.

use thiserror::Error;

/// General-purpose x86-64 register identifiers in architectural encoding order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Register {
    Rax = 0, Rcx = 1, Rdx = 2, Rbx = 3,
    Rsp = 4, Rbp = 5, Rsi = 6, Rdi = 7,
    R8 = 8, R9 = 9, R10 = 10, R11 = 11,
    R12 = 12, R13 = 13, R14 = 14, R15 = 15,
}

/// The intentionally limited instruction set implemented by this first slice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    Nop,
    MoveImmediate64 { register: Register, value: u64 },
    AddRaxImmediate8 { value: i8 },
    JumpRelative8 { displacement: i8 },
    Return,
    Breakpoint,
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum CpuError {
    #[error("instruction pointer is outside the supplied code buffer")]
    InstructionPointerOutOfRange,
    #[error("truncated instruction")]
    TruncatedInstruction,
    #[error("unsupported x86-64 opcode")]
    UnsupportedInstruction,
    #[error("instruction pointer arithmetic overflow")]
    InstructionPointerOverflow,
}

/// Minimal architectural state for deterministic interpreter tests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CpuState {
    pub registers: [u64; 16],
    pub rip: u64,
    pub zero_flag: bool,
    pub sign_flag: bool,
}

impl Default for CpuState {
    fn default() -> Self {
        Self { registers: [0; 16], rip: 0, zero_flag: false, sign_flag: false }
    }
}

impl CpuState {
    pub fn register(&self, register: Register) -> u64 {
        self.registers[register as usize]
    }

    pub fn set_register(&mut self, register: Register, value: u64) {
        self.registers[register as usize] = value;
    }

    /// Decode and execute exactly one instruction from a bounded code slice.
    ///
    /// RIP is an offset into code, not a guest virtual address. Memory mapping,
    /// stack semantics, exceptions, and the full x86 ABI are future work.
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
            Instruction::AddRaxImmediate8 { value } => {
                let result = self.register(Register::Rax).wrapping_add(value as i64 as u64);
                self.set_register(Register::Rax, result);
                self.zero_flag = result == 0;
                self.sign_flag = (result as i64) < 0;
                self.rip = next;
            }
            Instruction::JumpRelative8 { displacement } => {
                self.rip = next.checked_add_signed(displacement as i64)
                    .ok_or(CpuError::InstructionPointerOverflow)?;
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

/// Decode one instruction. Returns the instruction and its encoded byte length.
pub fn decode(bytes: &[u8]) -> Result<(Instruction, usize), CpuError> {
    let opcode = *bytes.first().ok_or(CpuError::TruncatedInstruction)?;
    match opcode {
        0x90 => Ok((Instruction::Nop, 1)),
        0xC3 => Ok((Instruction::Return, 1)),
        0xCC => Ok((Instruction::Breakpoint, 1)),
        0xEB => {
            let displacement = *bytes.get(1).ok_or(CpuError::TruncatedInstruction)? as i8;
            Ok((Instruction::JumpRelative8 { displacement }, 2))
        }
        0x48..=0x4F if bytes.get(1).is_some_and(|b| (0xB8..=0xBF).contains(b)) => {
            let rex = opcode;
            let op = bytes[1];
            let imm = bytes.get(2..10).ok_or(CpuError::TruncatedInstruction)?;
            let value = u64::from_le_bytes(imm.try_into().map_err(|_| CpuError::TruncatedInstruction)?);
            let index = ((op - 0xB8) | ((rex & 1) << 3)) as usize;
            let register = register_from_index(index);
            Ok((Instruction::MoveImmediate64 { register, value }, 10))
        }
        0x48 if bytes.get(1) == Some(&0x83) && bytes.get(2) == Some(&0xC0) => {
            let value = *bytes.get(3).ok_or(CpuError::TruncatedInstruction)? as i8;
            Ok((Instruction::AddRaxImmediate8 { value }, 4))
        }
        _ => Err(CpuError::UnsupportedInstruction),
    }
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
    fn decodes_and_executes_mov_imm64() {
        let code = [0x48, 0xB8, 0x78, 0x56, 0x34, 0x12, 0, 0, 0, 0];
        let mut cpu = CpuState::default();
        assert!(matches!(cpu.step(&code), Ok(StepOutcome::Executed { .. })));
        assert_eq!(cpu.register(Register::Rax), 0x1234_5678);
        assert_eq!(cpu.rip, 10);
    }

    #[test]
    fn executes_add_and_updates_zero_flag() {
        let mut cpu = CpuState::default();
        cpu.set_register(Register::Rax, u64::MAX);
        cpu.step(&[0x48, 0x83, 0xC0, 1]).unwrap();
        assert_eq!(cpu.register(Register::Rax), 0);
        assert!(cpu.zero_flag);
        assert!(!cpu.sign_flag);
    }

    #[test]
    fn executes_short_jump_relative_to_next_instruction() {
        let mut cpu = CpuState::default();
        cpu.step(&[0xEB, 0x02, 0x90, 0x90, 0xC3]).unwrap();
        assert_eq!(cpu.rip, 4);
        assert_eq!(cpu.step(&[0xEB, 0x02, 0x90, 0x90, 0xC3]), Err(CpuError::InstructionPointerOutOfRange));
    }

    #[test]
    fn reports_unsupported_and_truncated_opcodes() {
        assert_eq!(decode(&[0x0F]), Err(CpuError::UnsupportedInstruction));
        assert_eq!(decode(&[0xEB]), Err(CpuError::TruncatedInstruction));
        assert_eq!(decode(&[]), Err(CpuError::TruncatedInstruction));
    }

    #[test]
    fn return_and_breakpoint_are_explicit_stop_conditions() {
        let mut cpu = CpuState::default();
        assert_eq!(cpu.step(&[0xC3]), Ok(StepOutcome::Returned));
        assert_eq!(cpu.step(&[0xCC]), Ok(StepOutcome::Breakpoint));
    }
}
