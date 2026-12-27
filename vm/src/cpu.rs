//! This module contains the CPU Internals.
//! The CPU consists of:
//! - Program memory
//! - Data memory
//! - A stack.
//! - A program counter.
//! - An argument pointer register.
//! 
//!  As such, this is a modified harverd machine.
//! 
//! Included here are the basic logic to do fetchs and stores from each.  
//! Note that data in the program memory are instructions
//! 
use crate::instructions::Instruction;

/// Values in memory are either u32 or f32 in this VM.
#[derive(Clone, Copy)]
union Value  {
    i : u32, 
    f : f32
}
/// The CPU memory and registers.

pub struct CPU {
    data   : Vec<Value>,         // data memory
    program: Vec<Instruction>,   // program memory
    stack  : Vec<Value>,         // stack memory.
    pc     : usize,                // program counter.
    ap     : usize,                // argument pointer to stack memory.
}

impl CPU {
    /// Create a new CPU object.  I suppose
    /// that in some implementations, 
    /// multiple CPUS could be implemented each in a separate thread to
    /// siumulate a multicore architecture.
    /// 
    /// @param data_size - Size of the data memory (fixed size).
    /// @param program_size - size of the program memory (fixed size).
    /// @note stack is variable sized, sp is implied by the length of that vector.
    ///        pc and ap are initialized to zero.
    pub fn new(data_size : usize, program_size: usize) -> CPU {
        CPU {
            data : vec![Value {i:0}; data_size],
            program: vec![Instruction::halt ; program_size],
            stack: Vec::new(),
            pc : 0,
            ap : 0
        }

    }
    // minimal microcode:

    ///
    /// Load the argument pointer from 
    /// the implied stack pointer.
    /// This is normally done just before
    /// pushing function arguments on the stack.
    ///  
    pub fn set_ap(&mut self) {
        self.ap = self.stack.len();
    }
    /// Push data on the stack:
    /// @param item : Value  - value to push.
    pub fn push(&mut self, item : Value) {
        self.stack.push(item)
    }
    /// Pop a value from the stack.
    /// panics on stack underflow as that's
    /// a bug in the program.
    pub fn pop(&mut self) -> Value { 
        self.stack.pop().expect(" **EXECUTION BUG** Stack underflow!")
        
    }
    /// Fetch the instruction and increment the program
    /// counter.. note this means relative branches must allow for that.
    /// falling off the end is a panic!
    /// @return Instruction
    pub fn fetch_instruction(&mut self) -> Instruction {
        let result = self.program[self.pc];
        self.pc     += 1;
        result
    }
    /// fetch data from somwhere:
    /// @param offset - offset to fetch.
    /// @return Value - the value at that offset.
    /// @note panics if off the end of memroy.
    fn fetch_data(self, offset : usize) -> Value { 
        self.data[offset]
    }
    ///
    ///  Get an argument from the argument pointer.
    /// 
    /// @param num - parameter number (offset to the arg pointer.)
    /// Panics if this overflows the stack.
    /// 
    fn arg_fetch(&mut self, num : usize) -> Value {
        self.stack[self.ap+num]
    }
    /// Load the program memory:
    /// @param base - the base address at which to start the load.
    /// @param program - the instructions to load starting at that address.
    /// @note panics if we run off the end of the program memory.
    /// 
    fn load_program(&mut self, base : usize, program : &[Instruction]) {
        let mut p = base;
        for inst in program {
            self.program[p] = *inst;
            p += 1;
        }

    }
    /// Load the data memory
    /// @param base - stating address of the data to load.
    /// @param data  - data to load there.
    /// @note panics if we run off the end of the data memory
    fn load_data(&mut self, base : usize, data : &[Value]) {
        let mut p = base;
        for datum in data {
            self.data[p] = *datum;
            p += 1;
        }
    }

}

// tests.