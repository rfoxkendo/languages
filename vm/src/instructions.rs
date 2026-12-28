//! Contains the instruction definitions and code to execute them.
//! 
//! 
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Instruction {
    halt,           // Halt the machine.
    nop,            // Do nothing
    pushii(i32),    // Push integer immediate.
    pushif(f32),    // Push float immediate.
}