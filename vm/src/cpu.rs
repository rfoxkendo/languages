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
use std::fmt::Display;
use std::fmt;

/// Values in memory are either u32 or f32 in this VM.
#[derive(Clone, Copy)]
union Value  {
    i : i32, 
    f : f32
}

impl Display for Value {
    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
        let i = unsafe {self.i};
        let f = unsafe {self.f};
        write!(fmt, "i : {} f: {}", i,f)
        
    }
}
/// The CPU memory and registers.

pub struct CPU {
    data   : Vec<Value>,         // data memory
    program: Vec<Instruction>,   // program memory
    stack  : Vec<Value>,         // stack memory.
    pc     : usize,              // program counter.
    ap     : usize,              // argument pointer to stack memory.
    fp     : usize,              // automatic variable frame pointer.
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
            ap : 0,
            fp : 0
        }

    }
    // minimal micro-ops:

    ///
    /// Load the argument pointer from 
    /// the implied stack pointer.
    /// This is normally done just before
    /// pushing function arguments on the stack.
    ///  
    pub fn set_ap(&mut self) {
        self.ap = self.stack.len();
    }
    /// Load the frame pointer fromt the implied stack pointer.
    /// 
    pub fn set_fp(&mut self) {
        self.fp = self.stack.len();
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
    /// pop as integer.
    pub fn popi(&mut self) -> i32 {
        let value = self.pop();
        unsafe { value.i }
    }
    /// pop as float.
    pub fn popf(&mut self) -> f32 {
        let value = self.pop();
        unsafe { value.f }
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
    fn fetch_data(&self, offset : usize) -> Value { 
        self.data[offset]
    }
    // Fetch data as integer:
    fn fetch_datai(&self, offset : usize) -> i32 {
        unsafe {self.fetch_data(offset).i}
    }
    // fetch data as float.
    fn fetch_dataf(&self, offset : usize) -> f32 {
        unsafe {self.fetch_data(offset).f}
    }
    /// Store a datum in the data memory:
    /// @param offset - the offset at which to store it.
    /// @param value  - The value to store.
    fn store_data(&mut self, offset : usize, value : Value) {
        self.data[offset]  = value;
    }
    ///
    ///  Get an argument from the argument pointer.
    /// 
    /// @param num - parameter number (offset to the arg pointer.)
    /// @retur Value
    /// Panics if this overflows the stack.
    /// 
    fn arg_fetch(&self, num : usize) -> Value {
        self.stack[self.ap+num]
    }
    ///  Fetch relative to frame pointer.
    /// @param offset - offset from frame pointer
    /// @return Value
    fn var_fetch(&self, offset : usize) -> Value {
        self.stack[self.fp + offset]
    }
    /// Store relative to frame pointer
    /// @param offset - Offset to frame pointer.
    /// @param data   - Value to store.
    ///
    fn var_store(&mut self, offset : usize, data : Value) {
        self.stack[self.fp + offset] = data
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
#[cfg(test)]
mod cpu_tests {
    use super::*;
    use std::assert_matches;
    fn set_up() -> CPU {
        // Make a minimal CPU:

        CPU::new(10, 10)
    }
    #[test]
    fn new() {
        let cpu = set_up();
        assert_eq!(10, cpu.data.len());
        assert_eq!(10, cpu.program.len());
        assert_eq!(0, cpu.stack.len());
        assert_eq!(0, cpu.pc);
        assert_eq!(0, cpu.ap);
        assert_eq!(0, cpu.fp);
    }

    // Push
    #[test]
    fn push_1() {
        let mut cpu = set_up();
        cpu.push(Value {i : 1234})
        ;
        assert_eq!(1, cpu.stack.len());
        assert_eq!(1234, unsafe {cpu.stack[0].i});
    }
    #[test]
    fn push_2() {
        let mut cpu = set_up();
        cpu.push(Value{f : 3.1416});
        assert_eq!(1, cpu.stack.len());
        assert_eq!(3.1416, unsafe {cpu.stack[0].f});
    }

    #[test]
    #[should_panic]
    fn pop_1() {
        let mut cpu = set_up();
        cpu.push(Value {i: 1234});
        assert_eq!(1234, unsafe{cpu.pop().i});

        // Another pop panics:

        cpu.pop();

    }
    #[test]
    fn pop_2() {
        let mut cpu = set_up();
        cpu.push(Value{f : 3.1416});
        assert_eq!(3.1416, unsafe {cpu.pop().f});
    }

    // convenience typed pops:
    
    #[test]
    fn pop_3() {
        let mut cpu = set_up();
        cpu.push(Value {i : 1234});
        assert_eq!(1234, cpu.popi());

        cpu.push(Value {f:3.1416});
        assert_eq!(3.1416, cpu.popf());
    }
    // Instruction fetches:  Everything is pre-loaded with halt.
    // we can fetch 10 of them:

    #[test]
    fn fetchi_1() {
        let mut cpu = set_up();
        for _  in 1..11 {
            assert_matches!(cpu.fetch_instruction(), Instruction::halt);
        }
    }
    #[test]
    #[should_panic]
    fn fetchi_2() {
        // fetch off the end:
        let mut cpu = set_up();
        for _ in 1..11 {
            cpu.fetch_instruction();
        }
        cpu.fetch_instruction();
        
    }
    // Data fetches.

    #[test]
    fn fetch_1() {
        // Fetch ok for ints.:
        let mut cpu = set_up();
        for i in 0..10 {
            cpu.data[i] = Value  {i:i as i32};    // Store counting pattern.
        }
        for i in 0..10 {
            assert_eq!(i as i32, unsafe {cpu.fetch_data(i).i});
        }
    }
    #[test]
    fn fetch_2() {
        // fetch ok for ints via datai:

        let mut cpu = set_up();
        for i in 0..10 {
            cpu.data[i] = Value {i:i as i32}
        }
        for i in 0..10 {
            assert_eq!(i as i32,  cpu.fetch_datai(i));
        }
    }
    #[test]
    #[should_panic]
    fn fetch_3() {
        // Fetch crashes.
        let mut cpu = set_up();
        let i = cpu.fetch_data(10);
    }
    #[test]
    fn fetch_4() {
        // fetch floats.

        let mut cpu = set_up();
        for i in 0..10 {
            cpu.data[i] = Value {f: i as f32 * 0.5};   // Should be  ok...
        }
        for i in 0..10 {
            assert_eq!(i as f32 * 0.5, cpu.fetch_dataf(i));
        }
    }

    // data stores.

    #[test]
    fn store_1() {
        // Stere integers no bounds overrun:

        let mut cpu = set_up();
        for i in 0..10 {
            cpu.store_data(i, Value{ i: i as i32});
        }
        for i in 0..10 {
            assert_eq!(i as i32, cpu.fetch_datai(i));
        }

    }
    #[test]
    fn store_2() {
        // store floats, no bounds overrun:

        let mut cpu = set_up();
        for i in  0..10 { 
            cpu.store_data(i, Value { f: i as f32 * 0.5});
        }
        for i in 0..10 {
            assert_eq!(i as f32 * 0.5 , cpu.fetch_dataf(i));
        }
    }

    #[test]
    #[should_panic]
    fn store_3() {
        // out of bounds:
        let cpu = set_up();
        cpu.fetch_data(10);
    }

    // fetches relative to AP

    #[test]
    fn argfetch_1() {
        // Fetch ints no overflow:
        let mut cpu = set_up();
        cpu.push(Value{i: 0});  
        cpu.set_ap();                        // 1
        assert_eq!(1, cpu.ap);               // Makesure set_ap works.

        for i in 1..10 {
            cpu.push(Value{i : i as i32});
        }
        for i in 0..9 {
            assert_eq!(i+1 as i32, unsafe {cpu.arg_fetch(i as usize).i} );
        }
    }
    #[test]
    fn argfetch_2() {
        // as above but for floats:

        let mut cpu = set_up();
        cpu.push(Value{i : 0});
        cpu.set_ap();                  // Already tested.
        for i in 1..10 {
            cpu.push(Value{f : i as f32 *0.5});
        }
        for i in 0..9 {
            assert_eq!((i + 1) as f32 * 0.5, unsafe {cpu.arg_fetch( i as usize).f });
        }
    }
    #[test]
    #[should_panic]
    fn argfetch_3() {
        // overflow stack fetch:

        let mut cpu = set_up();
        cpu.push(Value {i : 0});
        cpu.arg_fetch(9);                       // Panics.

    }

    // fetches/stores relative to fp



    // program load

    // data memory load



}