//! Contains the instruction definitions and code to execute them.
//! 
//! 
use crate::cpu::{CPU, Value};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Instruction {
    halt,               // halt cpu.
    nop,                // NO-OP.
    pop,                // drop stack top.
    pushfrom(i32),      // Push from absolute data addr.
    pushif(f32),        // push float immediate.
    pushii(i32),        // push  int immediate.
    push,               // push value with address at top of stack (which is dropped).
    pusharg(i32),       // push from offset to ap.      
    pushvar(i32),       // push from offset to frame pointer.
    store(i32),         // pops and store to immediate address.
    storeind,           // pop address from top of stack and pop top to that address.
    addii(i32),         // Add integer immediate.
    addif(f32),         // add float immediate.
    addi,               // add two stack top integers.
    addf,               // add two stack top floats.
    float,              // convert integer top to float
    trunc,              // truncate top float to int.
    round,              // round top float to int.
    muli,               // Multiply top 2 ints         
    mulii(i32),         // multiply top int by immediate
    mulf,               // multiply top 2 floats.
    mulif(f32),         // multiply top float by immedate.
    divi,               // dvide top+1 integer by top integer gives only quotient
    divii(i32),         // divide top integer by immediate integer.
    rem,                // same as divi but yields remainder.
    remi(i32),          // same as divii but yields remainder.
    divf,               // divide top 2 floats.
    divif(f32),         // divide top float by immediate.
    andi(i32),          // and immediate (bitwise)
    ori(i32),           // or immediate  (bitwise)
    andtop,             // and top two ints
    ortop,              // or top 2 ints.
    landi(i32),         // logical and immediate
    land,               // logical and top two
    lori(i32),          // logical and immediate
    lor,                // logical or top two
    jmp(i32),           // jump to absolute.
    br(i32),            // branch relative.
    beq(i32),           // branch if top is 0 
    bne(i32),           // branch if top is not equal
    bgt(i32),           // branch if top  is > 0
    blt(i32),           // branch if top is < 0
    call(i32),          // subroutine call (absolute)
    bsr(i32),           // relative subroutine call.
    ret,                // Return to caller.
    retfunc,            // return to caller but leave stack top at caller's stack top.
    swap,               // swap top two stack elements.
    dup,                // dup duplicate top element.
    outch,              // output top char to stdout.
    inch,               // input from stdin to top.
}
/// The implementation supports executing instrutions on a cpu.
/// The method is execute which takes a mutable CPU and an instruction,
/// executes it and retursn a bool indicating if the CPU is still running.
/// Presumably there's an external thing that fetches and executes instructions
/// until the CPU is halted.
///
impl Instruction {
    pub fn execute(self, cpu : &mut CPU) -> bool {
        
        match self {
            Instruction::halt => false,
            Instruction::nop  => true,
            Instruction::pop  => {
                let _ = cpu.pop();
                true
            }
            Instruction::pushfrom(addr) => {
                let value = cpu.fetch_data(addr as usize);
                cpu.push(value);
                true
            }
            Instruction::pushii(value) => {
                cpu.push(Value { i: value});
                true
            }
            Instruction::pushif(value) => {
                cpu.push(Value { f : value});
                true
            }
            Instruction::push => {
                // Address of data to push is at top of stack:

                let from = cpu.popi() as usize;
                cpu.push(cpu.fetch_data(from));
                true
            }
            Instruction::pusharg(offset) => {
                cpu.push(cpu.arg_fetch(offset as usize));
                true
            }
            Instruction::pushvar(offset) => {
                cpu.push(cpu.var_fetch(offset as usize));
                true
            }
            Instruction::store(addr) => {
                let data          = cpu.pop();
                cpu.store_data(addr as usize, data);
                true
            }
            Instruction::storeind => {
                let addr = cpu.popi() as usize;
                let data        = cpu.pop();  
                cpu.store_data(addr, data);
                true
            }
            _ => {
                panic!("Unrecognized operation {:?}", self);
            }
        }
        
    }
}

#[cfg(test)]
mod instruction_tests {
    use super::*;
    use crate::cpu::{CPU, Value};


    fn set_up() -> CPU {
        CPU::new(100,100)
    }

    #[test]
    fn halt() {
        let mut cpu = set_up();
        assert!(! Instruction::halt.execute(&mut cpu));
    }
    #[test]
    fn no_op() {
        let mut cpu = set_up();
        assert!((Instruction::nop.execute(&mut cpu)));
    }
    #[test]
    fn pop_1() {
        // No underflow:

        let mut cpu = set_up();
        cpu.push(Value{ i: 2134});
        Instruction::pop.execute(&mut cpu);

    }
    #[test]
    #[should_panic]
    fn pop_2() {
        // pop empty stack is panic!
        let mut cpu = set_up();
        Instruction::pop.execute(&mut cpu);
    }

    #[test]
    fn pushfrom_1() {
        // push from valid address:
        let mut cpu = set_up();
        cpu.store_data(10, Value {i: 1234});
        Instruction::pushfrom(10).execute(&mut cpu);

        // Should be able to popi from stack and get a 1234

        assert_eq!(1234, cpu.popi());
    }
    #[test]
    #[should_panic]
    fn pushfrom_2() {
        // push from invalid address panics.

        let mut cpu = set_up();
        Instruction::pushfrom(300).execute(&mut cpu);
    }

    #[test]
    fn pushi_1() {
        // push integer immedate:
        let mut cpu = set_up();
        Instruction::pushii(1234).execute(&mut cpu);
        assert_eq!(1234, cpu.popi());

    }
    #[test]
    fn pushi_2() {
        // push float immediate.
        let mut cpu = set_up();
        Instruction::pushif(3.14159).execute(&mut cpu);
        assert_eq!(3.14159, cpu.popf());

    }

    #[test]
    fn pushind_1() {
        // push from data address at top of stack.
        let mut cpu = set_up();
        Instruction::pushii(10).execute(&mut cpu);    // We'll push what's in location 10.
        cpu.store_data(10, Value {i:1234});
        Instruction::push.execute(&mut cpu);
        assert_eq!(1234, cpu.popi());
    }
    #[test]
    #[should_panic]
    fn pushind_2() {
        // Push invalid addresss:

        let mut cpu = set_up();
        Instruction::pushii(350).execute(&mut cpu);
        Instruction::push.execute(&mut cpu);
    } 

    #[test]
    fn pusharg_1() {
        // push what's at the offset relative to the ap to the stack.

        let mut cpu = set_up();
        Instruction::pushii(1234).execute(&mut cpu);
        cpu.set_ap();                   // now fill in some args:
        for i in 0..10 {
            Instruction::pushii(i as i32).execute(&mut cpu);
        }
        // push mor stuff:

        for _ in 0..10 {
            Instruction::pushii(0xffff).execute(&mut cpu);
        }
        // Now do the arg fetches:

        for i in 0..10 {
            Instruction::pusharg(i as i32).execute(&mut cpu);

            // Stack top shoulid be i:

            assert_eq!(i as i32, cpu.popi());
        }
    }
    #[test]
    #[should_panic]
    fn pusharg_2() {
        // apbased overflow:

        let mut cpu = set_up();
        Instruction::pusharg(300).execute(&mut cpu);
    }

    #[test]
    fn pushvar_1() {
        // ok push relative to frame pointer.

        let mut cpu = set_up();
        Instruction::pushii(1234).execute(&mut cpu);
        cpu.set_fp();                   // now fill a frame
        for i in 0..10 {
            Instruction::pushii(i as i32).execute(&mut cpu);
        }
        // push mor stuff:

        for _ in 0..10 {
            Instruction::pushii(0xffff).execute(&mut cpu);
        }
        // Now do the var fetches:

        for i in 0..10 {
            Instruction::pushvar(i as i32).execute(&mut cpu);

            // Stack top shoulid be i:

            assert_eq!(i as i32, cpu.popi());
        }
    }
    #[test]
    #[should_panic]
    fn pushvar_2() {
        // push from off end of memory relative to frame pointer:

        let mut cpu = set_up();
        Instruction::pushvar(300).execute(&mut cpu);
    }

    #[test]
    fn store_1() {
        // store to immediate address. ok.

        let mut cpu = set_up();
        Instruction::pushii(1234).execute(&mut cpu);
        Instruction::store(10).execute(&mut cpu);

        assert_eq!(1234, cpu.fetch_datai(10));
    }
    #[test]
    #[should_panic]
    fn store_2() {
        // store immediate addre... off end.

        let mut cpu = set_up();
        Instruction::pushii(1234).execute(&mut cpu);
        Instruction::store(310).execute(&mut cpu);   // panics.
    }
    #[test]
    fn store_3() {
        // store indirect.

        let mut cpu = set_up();
        Instruction::pushii(1234).execute(&mut cpu);    // data.
        Instruction::pushii(15).execute(&mut cpu);      // data addresss.
        Instruction::storeind.execute(&mut cpu);         // Store 1234 -> 15.

        assert_eq!(1234, cpu.fetch_datai(15));

    }
    #[test]
    #[should_panic]
    fn store_4() {
        // store indirect bad address:

        let mut cpu = set_up();
        Instruction::pushii(1234).execute(&mut cpu);    // data.
        Instruction::pushii(415).execute(&mut cpu);      // data addresss.
        Instruction::storeind.execute(&mut cpu);         // Store 1234 -> 15.
    }
}