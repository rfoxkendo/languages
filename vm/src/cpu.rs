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
pub union Value  {
    pub i : i32, 
    pub f : f32,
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
    pub fn fetch_data(&self, offset : usize) -> Value { 
        self.data[offset]
    }
    // Fetch data as integer:
    pub fn fetch_datai(&self, offset : usize) -> i32 {
        unsafe {self.fetch_data(offset).i}
    }
    // fetch data as float.
    pub fn fetch_dataf(&self, offset : usize) -> f32 {
        unsafe {self.fetch_data(offset).f}
    }
    /// Store a datum in the data memory:
    /// @param offset - the offset at which to store it.
    /// @param value  - The value to store.
    pub fn store_data(&mut self, offset : usize, value : Value) {
        self.data[offset]  = value;
    }
    ///
    ///  Get an argument from the argument pointer.
    /// 
    /// @param num - parameter number (offset to the arg pointer.)
    /// @retur Value
    /// Panics if this overflows the stack.
    /// 
    pub fn arg_fetch(&self, num : usize) -> Value {
        self.stack[self.ap+num]
    }
    ///  Fetch relative to frame pointer.
    /// @param offset - offset from frame pointer
    /// @return Value
    pub fn var_fetch(&self, offset : usize) -> Value {
        self.stack[self.fp + offset]
    }
    /// Store relative to frame pointer
    /// @param offset - Offset to frame pointer.
    /// @param data   - Value to store.
    ///
    pub fn var_store(&mut self, offset : usize, data : Value) {
        self.stack[self.fp + offset] = data
    }
    /// Push the arg pointer.
    /// 
    pub fn push_ap(&mut self) {
        let ap = Value {i : (self.ap as i32)};
        self.push(ap);
    }
    ///
    /// Pop the argumetn pointer.
    ///
    pub fn pop_ap(&mut self) {
        self.ap = self.popi() as usize;
    }
    ///  Push the frame  pointer.
    ///
    pub fn push_fp(&mut self) {
        let fp = Value {i : (self.fp as i32)};
        self.push(fp);

    }
    /// Pop the frame pointer
    ///
    pub fn pop_fp(&mut self) {
        self.fp = self.popi() as usize;
    }

    /// Push pc.

    pub fn push_pc(&mut self) {
        let pc =  Value {i : (self.pc as i32)};
        self.push(pc);
    }
    /// pop the program counter.
    /// 
    pub fn pop_pc(&mut self) {
        self.pc = self.popi() as usize;
        if self.pc >= self.program.len() {
            panic!("pop of pc to {} is off the end of program store ({})", self.pc, self.program.len());
        }
    }

    // Stuff needed to branch


    /// Set the program counter with an absolute value.
    /// @param value - new value for the pc.
    pub fn set_pc(&mut self, value : usize) {
        self.pc = value;
        if self.pc >= self.program.len() {
            panic!("Call to {} is off the end of program store ({})", self.pc, self.program.len());
        }
    }
    /// Add a value tothe PC
    /// @param offset - the value to add.
    pub fn add_pc(&mut self, offset : i32) {
        self.pc = self.pc.checked_add_signed(offset as isize).expect("Branch offset overflows");
        if self.pc >= self.program.len() {
            panic!("add_pc resulted in {}  which is off the end of program store ({})", self.pc, self.program.len());
        }
    }


    /// Load the program memory:
    /// @param base - the base address at which to start the load.
    /// @param program - the instructions to load starting at that address.
    /// @note panics if we run off the end of the program memory.
    /// 
    pub fn load_program(&mut self, base : usize, program : &[Instruction]) {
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
    pub fn load_data(&mut self, base : usize, data : &[Value]) {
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
    use crate::instructions::Instruction;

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
        let cpu = set_up();
        let _i = cpu.fetch_data(10);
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

    #[test]
    fn framefetch_1() {
        // Integer variables. range ok.

        let mut cpu = set_up();
        cpu.push(Value {i: 0});
        cpu.set_fp();                          // Begin variable frame.
        for ii in 1..5 {
            cpu.push(Value{i : ii as i32});
        }
        // THe frame as number 1..5:

        for i in 1..5 {
            let offset = i-1;
            assert_eq!(i as i32, unsafe {cpu.var_fetch(offset).i});
        }
    }
    #[test]
    fn framefetch_2() {
        // real variables.

        let mut cpu = set_up();
        cpu.push(Value { i : 0});
        cpu.set_fp();
        for i in 1..5 {
            cpu.push(Value {f: i as f32 * 0.5});
        }
        for i in 1..5 {
            let offset = i-1;
            assert_eq!(i as f32 * 0.5, unsafe {cpu.var_fetch(offset).f});
        }
    }
    #[test]
    #[should_panic]
    fn framefetch_4() {
        // Should panic...
        let mut cpu = set_up();

        cpu.set_fp();
        cpu.var_fetch(11);

    }
    // Register push/pops.

    //Push/pop pc.

    #[test]
    fn pushpc() {
        let mut cpu = set_up();
        cpu.pc=5;
        cpu.push_pc();
        assert_eq!(5, cpu.popi());
    }
    #[test]
    fn poppc() {
        let mut cpu = set_up();
        cpu.push(Value{i: 3});
        cpu.pop_pc();
        assert_eq!(3, cpu.pc);
    }

    // push/pop argument pointer.

    #[test]
    fn pushap() {
        let mut cpu = set_up();
        cpu.ap = 6;
        cpu.push_ap();
        assert_eq!(6, cpu.popi());
    }
    #[test]
    fn popap() {
        let mut cpu = set_up();
        cpu.push(Value { i : 5});
        cpu.pop_ap();
        assert_eq!(5, cpu.ap);
    }

    // push/pop frame pointer.

    #[test]
    fn pushfp() {
        let mut cpu = set_up();

        cpu.fp = 1;
        cpu.push_fp();
        assert_eq!(1, cpu.popi());

    }
    #[test]
    fn popfp() {
        let mut cpu = set_up();
        cpu.push(Value {i : 2});
        cpu.pop_fp();
        assert_eq!(2, cpu.fp);
    }

    // program load

    #[test]
    fn pgmload_1() {
        // Non overflowing load

        let instr : [Instruction;2] = [Instruction::nop, Instruction::pushii(123)];
        let mut cpu = set_up();
        cpu.load_program(0, &instr);

        // load it again at an offset:

        cpu.load_program(5, &instr);

        // Now see if it's been loaded:

        assert_eq!(Instruction::nop, cpu.program[0]);
        assert_eq!(Instruction::pushii(123), cpu.program[1]);

        // Check that the offset program loaded too:

        assert_eq!(Instruction::nop, cpu.program[5]);
        assert_eq!(Instruction::pushii(123), cpu.program[6]);
    }
    #[test]
    #[should_panic]
    fn pgmload_2() {
        // overflow:

        let instr : [Instruction; 1] = [Instruction::nop];
        let mut cpu = set_up();

        cpu.load_program(10, &instr);
    }
    // data memory load

    #[test]
    fn dataload_1() {
        // Load some data successfully 

        let data : [Value; 2] = [Value {i: 1234}, Value{f : 3.1416}];
        let mut cpu = set_up();
        // Load the data in two locations.
        cpu.load_data(0, &data);
        cpu.load_data(6, &data);

        // the data is at offset 0:

        assert_eq!(1234, cpu.fetch_datai(0));
        assert_eq!(3.1416, cpu.fetch_dataf(1));

        // and it's at offset 6 too:
        //
        
        assert_eq!(1234, cpu.fetch_datai(6));
        assert_eq!(3.1416, cpu.fetch_dataf(7));

    }
    #[test]
    #[should_panic]
    fn dataload_2() {
        // Load off the end:

        let data : [Value; 1] = [Value { i: 0}];
        let mut cpu = set_up();

        cpu.load_data(10, &data);
    }
    // Program couner operations:

    #[test]
    fn setpc_1() {
        let mut cpu = set_up();
        cpu.set_pc(5);

        assert_eq!(5, cpu.pc)
    }
    #[test]
    fn addpc_1() {
        // positive offset:

        let mut cpu = set_up();
        cpu.add_pc(3);
        assert_eq!(3, cpu.pc);
    }
    #[test]
    fn addpc_2() {
        // negative ofset.
        let mut cpu = set_up();
        cpu.set_pc(5);
        cpu.add_pc(-2);
        assert_eq!(3, cpu.pc);
    }
    #[test]
    #[should_panic]
    fn addpc_3() {
        // PC underflow:

        let mut cpu = set_up();
        cpu.add_pc(-1);     // below 0.
    }
    #[test]
    #[should_panic]
    fn addpc_4() {
        let mut cpu = set_up();

        cpu.set_pc(usize::MAX);
        
        cpu.add_pc(1);
        
    }

}