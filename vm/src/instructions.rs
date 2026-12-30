//! Contains the instruction definitions and code to execute them.
//! 
//! 
use crate::cpu::{CPU, Value};
use std::io::{self, Write};
use console::Term;

#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(non_camel_case_types)]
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
    and,                // and top two ints
    andi(i32),          // and immediate (bitwise)
    or,                 // or top 2 ints.
    ori(i32),           // or immediate  (bitwise)
    complement,         // bit wise complement.
    shl,                //shift left. (<<).
    shli(i32),          // shift left immediate count.
    shr,                 // shift right >>
    shri(i32),          // Shift right immediate count.
    landi(i32),         // logical and immediate
    land,               // logical and top two
    lori(i32),          // logical and immediate
    lor,                // logical or top two
    lnot,               // logical not.
    jmp(i32),           // jump to absolute.
    br(i32),            // branch relative.
    beq(i32),           // branch if top is 0 
    bne(i32),           // branch if top is not 0
    bgt(i32),           // branch if top  is > 0
    blt(i32),           // branch if top is < 0
    call(i32),          // subroutine call (absolute)
    bsr(i32),           // relative subroutine call.
    jmpind,             // Jump to top of stack.
    brind,              // branch to top of stck.
    callind,            // call to top of stck.
    bsrind,             // call to offset at stck top.
    ret,                // Return to caller.
    retfunc,            // return to caller but leave stack top at caller's stack top.
    swap,               // swap top two stack elements.
    dup,                // dup duplicate top element.
    outchar,            // output top char to stdout.
    inchar,             // input from stdin to top.
}
/// The implementation supports executing instrutions on a cpu.
/// The method is execute which takes a mutable CPU and an instruction,
/// executes it and retursn a bool indicating if the CPU is still running.
/// Presumably there's an external thing that fetches and executes instructions
/// until the CPU is halted.
///
    
impl Instruction {
    // Local function push the registers needed for a call, in order these are:
    // fp, ap, pc:

    fn prepare_call(cpu : &mut CPU) {
        cpu.push_fp();
        cpu.push_ap();
        cpu.push_pc();

    }
    // pop stuff off the stack for a returnf

    fn prepare_return(cpu : &mut CPU) {
        cpu.pop_pc();
        cpu.pop_ap();
        cpu.pop_fp();

    }

    /// Execute the instruction on a cpu.
    ///
    /// @param cpu - the cpu to execute the instruction on.
    /// @return bool - true if that cpu is still running.
    ///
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
            Instruction::addii(addend) => {
                let top = cpu.popi();
                cpu.push(Value{ i: top + addend});
                true
            }
            Instruction::addif(addend) => {
                let top = cpu.popf();
                cpu.push(Value{ f: top + addend});
                true
            }
            Instruction::addi => {
                let i1 = cpu.popi();
                let i2 = cpu.popi();
                cpu.push(Value {i : i1+i2});
                true
            }
            Instruction::addf => {
                let f1 = cpu.popf();
                let f2 = cpu.popf();
                cpu.push(Value { f: f1 + f2});
                true
            }
            Instruction::float => {
                let top = cpu.popi() as f32;
                cpu.push(Value {f : top});
                true
            }
            Instruction::trunc => {
                let top = cpu.popf() as i32;   // truncates.
                cpu.push(Value { i : top});
                true
            }
            Instruction::round => {
                let result = cpu.popf().round() as i32;
                cpu.push(Value {i : result});
                true
            }
            Instruction::muli => {
                let m1 = cpu.popi();
                let m2 = cpu.popi();
                cpu.push(Value {i: m1*m2});
                true
            }
            Instruction::mulii(multiplicand) => {
                let m1 = cpu.popi();
                cpu.push(Value {i  : m1 * multiplicand});
                true
            }
            Instruction::mulf => {
                let m1= cpu.popf();
                let m2 = cpu.popf();
                cpu.push(Value {f: m1*m2}); 
                true
                
            }, 
            Instruction::mulif(multiplicand) => {
                let m1 = cpu.popf();
                cpu.push(Value {f: m1*multiplicand});
                true
            },
            Instruction::divi => {
                let divisor = cpu.popi();
                let dividend = cpu.popi();
                cpu.push(Value { i: dividend/divisor});
                true
            },
            Instruction::divii(divisor) => {
                let dividend = cpu.popi();
                cpu.push(Value {i : dividend/divisor});
                true
            },
            Instruction::rem => {
                let divisor = cpu.popi();
                let dividend = cpu.popi();
                cpu.push(Value { i: dividend % divisor});
                true
            },
            Instruction::remi(divisor) => {
                let dividend = cpu.popi();
                cpu.push(Value { i: dividend % divisor });
                true
            },
            Instruction::divf => {
                let divisor = cpu.popf();
                let dividend = cpu.popf();
                cpu.push(Value { f: dividend/divisor});
                true
            },
            Instruction::divif(divisor) => {
                let dividend = cpu.popf();
                cpu.push(Value{f : dividend/divisor});
                true
            },
            Instruction::and => {
                let a = cpu.popi();
                let b = cpu.popi();
                cpu.push(Value{i: a & b});
                true
            },
            Instruction::andi(a) => {
                let b = cpu.popi();
                cpu.push(Value{i: a & b});
                true
            },
            Instruction::or => {
                let a = cpu.popi();
                let b = cpu.popi();
                cpu.push(Value{i: a | b}); 
                true
            },
            Instruction::ori(a) => {
                let b = cpu.popi();
                cpu.push(Value{i: a | b});
                true
            },
            Instruction::complement => {
                let v = cpu.popi();
                cpu.push(Value{i : !v});
                true
            },
            Instruction::shl => {
                let count = cpu.popi();
                let value  = cpu.popi();
                cpu.push(Value{i : value << count});
                true
            },
            Instruction::shli(count) => {
                let value = cpu.popi();
                cpu.push(Value{i : value << count});
                true
            },
            Instruction::shr => {
                let count = cpu.popi();
                let value = cpu.popi();
                cpu.push(Value {i : value >> count});
                true
            },
            Instruction::shri(count) => {
                let value = cpu.popi();
                cpu.push(Value {i : value >> count});
                true
            },
            Instruction::landi(a) => {
                let b = cpu.popi();
                cpu.push(Value { i : if a != 0 &&  b != 0 {1} else {0}});
                true
            },
            Instruction::land => {
                let a = cpu.popi();
                let b = cpu.popi();
                cpu.push(Value { i : if a != 0 &&  b != 0 {1} else {0}});
                true
            },
            Instruction::lori(a) => {
                let b = cpu.popi();
                cpu.push(Value {i: if a != 0 || b != 0 {1} else {0}});
                true

            },
            Instruction::lor => {
                let a = cpu.popi();
                let b = cpu.popi();
                cpu.push(Value {i: if a != 0 || b != 0 {1} else {0}});
                true
            },
            Instruction::lnot => {
                let a = cpu.popi();
                cpu.push(Value { i : if a == 0 {1} else {0}});
                true
            },
            Instruction::jmp(to) => {
                cpu.set_pc(to as usize);
                true
            }, Instruction::br(relative) => {
                cpu.add_pc(relative);
                true
            },
            Instruction::beq(to) => {
                if cpu.popi() == 0 {
                    cpu.add_pc(to);
                }
                true
            },
            Instruction::bne(to) => {
                if cpu.popi() != 0 {
                    cpu.add_pc(to);
                }
                true
            },
            Instruction::bgt(to) => {
                if cpu.popi() > 0 {
                    cpu.add_pc(to);
                }
                true
            },
            Instruction::blt(to) => {
                if cpu.popi() < 0 {
                    cpu.add_pc(to);
                }
                true
            },
            Instruction::call(to) => {
                Instruction::prepare_call(cpu);                       // push stuff on stack.
                cpu.set_pc(to as usize);
                true
            },
            Instruction::bsr(to) => {
                Instruction::prepare_call(cpu);
                cpu.add_pc(to);
                true
            },
            Instruction::jmpind => {
                cpu.pop_pc();
                true
            },
            Instruction::brind => {
                let offset = cpu.popi();
                cpu.add_pc(offset);
                true
            },
            Instruction::callind => {
                let addr = cpu.popi() as usize;
                Instruction::prepare_call(cpu);
                cpu.set_pc(addr);
                true
            },
            Instruction::bsrind => {
                let offset = cpu.popi();
                Instruction::prepare_call(cpu);
                cpu.add_pc(offset);
                true
            },
            Instruction::ret => {
                Instruction::prepare_return(cpu);
                true
            },
            Instruction::retfunc => {
                let v = cpu.pop();    // return value.
                Instruction::prepare_return(cpu);
                cpu.push(v);           // leave function value on top.
                true
            },
            Instruction::swap => {
                let v1 = cpu.pop();
                let v2 = cpu.pop();
                cpu.push(v1);
                cpu.push(v2);
                true
            },
            Instruction::dup => {
                let v = cpu.pop();
                cpu.push(v);
                cpu.push(v);
                true
            },
            Instruction::outchar => {
                let c = char::from_u32(cpu.popi() as u32).expect("Invalid char on stack top");
                print!("{}", c);
                io::stdout().flush().expect("Unable to write to stdout");
                true
            },
            Instruction::inchar => {
                let term = Term::stdout();
                let ch = term.read_char().expect("Unable to read a character");
                cpu.push(Value { i : ch as i32 });
                true
            },
        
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
    fn pc(cpu : &mut CPU)  -> i32 {
        cpu.push_pc();
        cpu.popi()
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

    #[test]
    fn addi_1() {
        // Add immediate value to proper integer.
        let mut cpu = set_up();
        Instruction::pushii(1).execute(&mut cpu);
        Instruction::addii(2).execute(&mut cpu);

        assert_eq!(3, cpu.popi());
    }
    #[test]
    #[should_panic]
    fn addi_2() {
        // addi on empty stack

        let mut cpu = set_up();
        Instruction::addii(2).execute(&mut cpu);
    }
    #[test]
    fn addi_3() {
        // add immediate float:

        let mut cpu = set_up();
        Instruction::pushif(1.5).execute(&mut cpu);
        Instruction::addif(0.5).execute(&mut cpu);

        assert_eq!(2.0, cpu.popf());
    }
    #[test]
    #[should_panic]
    fn addi_4() {
        // add immed to empty stack panics.
        // 
        let mut cpu = set_up();
        Instruction::addif(0.5).execute(&mut cpu);
    }
    #[test]
    fn addint_1() {
        // add 2 integers at top of stack.

        let mut cpu = set_up();
        Instruction::pushii(1).execute(&mut cpu);
        Instruction::pushii(2).execute(&mut cpu);

        Instruction::addi.execute(&mut cpu);
        assert_eq!(3, cpu.popi());
    }
    #[test]
    #[should_panic]
    fn addint_2() {
        // need 2 elements on the stack else panics.

        let mut cpu = set_up();
        Instruction::pushii(1).execute(&mut cpu);
        Instruction::addi.execute(&mut cpu);   // panics.
    }

    #[test]
    fn addf_1() {
        // add top to elements on stack as floats.

        let mut cpu = set_up();

        Instruction::pushif(0.5).execute(&mut cpu);
        Instruction::pushif(1.5).execute(&mut cpu);

        Instruction::addf.execute(&mut cpu);

        assert_eq!(2.0, cpu.popf());
    }
    #[test]
    #[should_panic]
    fn addf_2() {
        // need 2 elements else panics.

        let mut cpu = set_up();
        Instruction::pushif(0.5).execute(&mut cpu);
        Instruction::addf.execute(&mut cpu);        // panics.
    }

    #[test]
    fn float_1() {
        //  convert top to float:

        let mut cpu = set_up();
        Instruction::pushii(1234).execute(&mut cpu);
        Instruction::float.execute(&mut cpu);

        assert_eq!(1234.0, cpu.popf());
    }
    #[test]
    #[should_panic]
    fn float_2() {
        // panics if stack empty.

        let mut cpu = set_up();

        Instruction::float.execute(&mut cpu);    // panics.
    }

    #[test]
    fn trunc_1() {
        // truncate float -> int at top.

        let mut cpu = set_up();
        Instruction::pushif(3.1416).execute(&mut cpu);
        Instruction::trunc.execute(&mut cpu);

        assert_eq!(3, cpu.popi());
    }
    #[test]
    #[should_panic]
    fn trunc_2() {
        // trunc panics on empty stack.

        let mut cpu = set_up();
        Instruction::trunc.execute(&mut cpu);   // panics.
    }

    #[test]
    fn round_1() {
        // round the float -> int. round down case.

        let mut cpu = set_up();
        Instruction::pushif(3.14).execute(&mut cpu);
        Instruction::round.execute(&mut cpu);

        assert_eq!(3, cpu.popi());

    }
    #[test]
    fn round_2() {
        // float -> int rounds up.

        let mut cpu = set_up();
        Instruction::pushif(3.51).execute(&mut cpu);
        Instruction::round.execute(&mut cpu);
        assert_eq!(4, cpu.popi());
    }

    #[test]
    #[should_panic]
    fn round_3() {
        // panic if empty stack.

        let mut cpu = set_up();
        Instruction::round.execute(&mut cpu);   // panics.
    }

    #[test]
    fn muli_1() {
        // integer multiply immediate.

        let mut cpu = set_up();
        Instruction::pushii(2).execute(&mut cpu);
        Instruction::pushii(3).execute(&mut cpu);
        Instruction::muli.execute(&mut cpu);

        assert_eq!(6, cpu.popi());
    }
    #[test]
    #[should_panic]
    fn muli_2() {
        // Integer multiply requires 2 stack elements.

        let mut cpu = set_up();
        Instruction::pushii(2).execute(&mut cpu);
        Instruction::muli.execute(&mut cpu); // panics.
    }

    #[test]
    fn muli_3() {
        // Mul top by immediate value.

        let mut cpu = set_up();
        Instruction::pushii(2).execute(&mut cpu);
        Instruction::mulii(3).execute(&mut cpu);
        assert_eq!(6, cpu.popi());
    }
    #[test]
    #[should_panic]
    fn muli_4() {
        // immediate multiply on empty stack panics.

        let mut cpu = set_up();
        Instruction::mulii(3).execute(&mut cpu); // panics.
    }

    #[test]
    fn mulf_1() {
        // multiply top two floats:

        let mut cpu = set_up();
        Instruction::pushif(0.5).execute(&mut cpu);
        Instruction::pushif(0.5).execute(&mut cpu);

        Instruction::mulf.execute(&mut cpu);
        assert_eq!(0.25, cpu.popf());
    }
    #[test]
    #[should_panic]
    fn mulf_2() {
        // Must be two floats on stack.

        let mut cpu = set_up();
        Instruction::pushif(0.5).execute(&mut cpu);

        Instruction::mulf.execute(&mut cpu);   // panics.
    }
    #[test]
    fn mulf_3() {
        // Multiply stack top  with immediate value:

        let mut cpu = set_up();
        Instruction::pushif(0.5).execute(&mut cpu);
        Instruction::mulif(0.5).execute(&mut cpu);

        assert_eq!(0.25, cpu.popf());
    }
    #[test]
    #[should_panic]
    fn mulf_4() {
        // multiply empty stack top panics.

        let mut cpu = set_up();
        Instruction::mulif(0.5).execute(&mut cpu);   // panics.
    }

    #[test]
    fn divi_1() {
        // Divide top two stack elements.  top+1/top:
        // truncating division.

        let mut cpu = set_up();
        Instruction::pushii(10).execute(&mut cpu);
        Instruction::pushii(2).execute(&mut cpu);

        Instruction::divi.execute(&mut cpu); // -> 5

        assert_eq!(5, cpu.popi());
    }
    #[test]
    #[should_panic]
    fn divi_2() {
        // must have 2 elemnts on the stack to divi eles panic

        let mut cpu = set_up();
        Instruction::pushii(10).execute(&mut cpu);
        Instruction::divi.execute(&mut cpu);     // panics.
    }
    #[test]
    fn divi_3() {
        // divide stack top by immediate value.
        let mut cpu = set_up();
        Instruction::pushii(10).execute(&mut cpu);
        Instruction::divii(5).execute(&mut cpu);

        assert_eq!(2, cpu.popi());
    }
    #[test]
    #[should_panic]
    fn divi_4() {
        // divii requires something on the stack

        let mut cpu = set_up();
        Instruction::divii(5).execute(&mut cpu);   // panics.
    }

    #[test]
    fn rem_1() {
        // remainder from stack pair (top+1 % top)

        let mut cpu = set_up();
        Instruction::pushii(10).execute(&mut cpu);
        Instruction::pushii(3).execute(&mut cpu);   
        Instruction::rem.execute(&mut cpu);

        assert_eq!(1, cpu.popi());

    }
    #[test]
    #[should_panic]
    fn rem_2() {
        // need 2 stack elements:

        let mut cpu = set_up();
        Instruction::pushii(10).execute(&mut cpu);
        Instruction::rem.execute(&mut cpu);   // panics.
    }
    #[test]
    fn rem_3() {
        // remainder immediate.
        let mut cpu = set_up();
        Instruction::pushii(10).execute(&mut cpu);
        Instruction::remi(4).execute(&mut cpu);

        assert_eq!(2, cpu.popi());
    }
    #[test]
    #[should_panic]
    fn rem_4() {
        // remi needs a stack item.

        let mut cpu = set_up();
        Instruction::remi(4).execute(&mut cpu);    // panics.
    }

    #[test]
    fn divf_1() {
        // divide floating as for divi

        let mut cpu = set_up();
        Instruction::pushif(1.0).execute(&mut cpu);
        Instruction::pushif(2.0).execute(&mut cpu);
        Instruction::divf.execute(&mut cpu);     // 0.5

        assert_eq!(0.5, cpu.popf());
    }
    #[test]
    #[should_panic]
    fn divf_2() {
        // divf needs 2 stack elements.,

        let mut cpu = set_up();
        Instruction::pushif(2.0).execute(&mut cpu);
        Instruction::divf.execute(&mut cpu);     // panics.
    }
    #[test]
    fn divf_3() {
        // divide stack top by immediate value.

        let mut cpu = set_up();
        Instruction::pushif(1.0).execute(&mut cpu);
        Instruction::divif(2.0).execute(&mut cpu);

        assert_eq!(0.5, cpu.popf());
    }
    #[test]
    #[should_panic]
    fn divf_4() {
        // need a stack elemnt to divi:

        let mut cpu = set_up();
        Instruction::divif(2.0).execute(&mut cpu);  // panics.
    }

    #[test]
    fn and_1() {
        // ANd top to stack elements (bitwise).

        let mut cpu = set_up();
        Instruction::pushii(0x7fffffff).execute(&mut cpu);
        Instruction::pushii(0xff).execute(&mut cpu);

        Instruction::and.execute(&mut cpu);  // => 0xff
        assert_eq!(0xff, cpu.popi());


    }
    #[test]
    #[should_panic]
    fn and_2() {
        // must have at least 2 stack elements for and

        let mut cpu = set_up();
        Instruction::pushii(0).execute(&mut cpu);
        Instruction::and.execute(&mut cpu);   //  panics.
    }
    #[test]
    fn and_3() {
        // and immediate
        
        let mut cpu = set_up();
        Instruction::pushii(0x7fffffff).execute(&mut cpu);
        Instruction::andi(0x7f000000).execute(&mut cpu);  // -> 0xfj000000

        assert_eq!(0x7f000000, cpu.popi());
    }
    #[test]
    #[should_panic]
    fn and_4() {
        // andi neds an element on the stack.

        let mut cpu = set_up();
        Instruction::andi(0x7fffffff).execute(&mut cpu);    //  panics.
    }

    #[test]
    fn or_1() {
        // bitwise or top 2 stack elements.

        let mut cpu = set_up();
        Instruction::pushii(0xff).execute(&mut cpu);
        Instruction::pushii(0xff00).execute(&mut cpu);

        Instruction::or.execute(&mut cpu);   // => 0xffff
        assert_eq!(0xffff, cpu.popi());
    }
    #[test]
    #[should_panic]
    fn or_2() {
        // Requires 2 stack elements:

        let mut cpu = set_up();
        Instruction::pushii(0xff).execute(&mut cpu);

        Instruction::or.execute(&mut cpu);   // panics.

    }
    #[test]
    fn or_3() {
        // or immmediate:

        let mut cpu = set_up();
        Instruction::pushii(0xff).execute(&mut cpu);
        Instruction::ori(0xff00).execute(&mut cpu); // -> 0xffff

        assert_eq!(0xffff, cpu.popi());

    }
    #[test]
    #[should_panic]
    fn or_4() {
        // ori needs something onthe stack.

        let mut cpu = set_up();
        Instruction::ori(0xff00).execute(&mut cpu); // panic.
    }

    #[test]
    fn complement_1() {
        // bitwise complement of stack top.

        let mut cpu = set_up();
        Instruction::pushii(0x55555555).execute(&mut cpu);
        Instruction::complement.execute(&mut cpu);

        assert_eq!(0xaaaaaaaa, cpu.popi() as u32);
    }
    #[test]
    #[should_panic]
    fn complement_2() {
        //panics on empty stack.
        let mut cpu = set_up();
        Instruction::complement.execute(&mut cpu);  // panics.

    }

    #[test]
    fn shl_1() {
        // shift top + 1 by top

        let mut cpu = set_up();
        Instruction::pushii(1).execute(&mut cpu);
        Instruction::pushii(4).execute(&mut cpu);
        Instruction::shl.execute(&mut cpu);   // -> 0x10

        assert_eq!(0x10, cpu.popi());
    }
    #[test]
    #[should_panic]
    fn shl_2() {
        // Need 2 stack elements to shl
        let mut cpu = set_up();
        Instruction::pushii(1).execute(&mut cpu);
        Instruction::shl.execute(&mut cpu);   // panics.
    }
    #[test]
    fn shl_3() {
        // shift with immediate count.

        let mut cpu = set_up();
        Instruction::pushii(1).execute(&mut cpu);
        Instruction::shli(4).execute(&mut cpu);

        assert_eq!(0x10, cpu.popi());
    }
    #[test]
    #[should_panic]
    fn shl_4() {
        // shli empty stack panics.
        let mut cpu = set_up();
        Instruction::shli(4).execute(&mut cpu); // panic.
    }

    #[test]
    fn shr_1() {
        // shift right count, value on stack in that order.

        let mut cpu = set_up();
        Instruction::pushii(0x100).execute(&mut cpu);
        Instruction::pushii(4).execute(&mut cpu);
        Instruction::shr.execute(&mut cpu);   // -> 0x10.

        assert_eq!(0x10, cpu.popi());
    }
    #[test]
    #[should_panic]
    fn shr_2() {
        // shr needs two stack elements.

        let mut cpu = set_up();
        Instruction::pushii(0x100).execute(&mut cpu);
        Instruction::shr.execute(&mut cpu);   // panics.

    }

    #[test]
    fn shr_3() {
        // shri

        let mut cpu = set_up();
        Instruction::pushii(0x100).execute(&mut cpu);
        Instruction::shri(4).execute(&mut cpu);
        assert_eq!(0x10, cpu.popi());
    }
    #[test]
    #[should_panic]
    fn shr_4() {
        // shri with empty stack panics.

        let mut cpu = set_up();
        
        Instruction::shri(4).execute(&mut cpu); // panics.
    }
    
    // logical operations: 0 is false and non-zero truthy.
    // leaving 0 or 1 on the stack.
    #[test]
    fn land_1() {
        // landi => False part of truth table.

        let mut cpu = set_up();
        Instruction::pushii(0).execute(&mut cpu);   // not truthy.
        Instruction::landi(1).execute(&mut cpu);    // -> False.
        assert_eq!(0, cpu.popi());

        Instruction::pushii(1).execute(&mut cpu);
        Instruction::landi(0).execute(&mut cpu);   // -> False.
        assert_eq!(0, cpu.popi());

        Instruction::pushii(0).execute(&mut cpu);
        Instruction::landi(0).execute(&mut cpu);   // -> false all three cases.

        assert_eq!(0, cpu.popi());
    }
    #[test]
    fn land_2() {
        // the True part of the truth table:

        let mut cpu = set_up();
        Instruction::pushii(1).execute(&mut cpu);
        Instruction::landi(1).execute(&mut cpu);   // -> true.

        assert_eq!(1, cpu.popi());
    }

    #[test]
    #[should_panic]
    fn land_3() {
        // landi needs somethig on the stack.

        let mut cpu = set_up();
        Instruction::landi(0).execute(&mut cpu);     // panics.
    }
    #[test]
    fn land_4() {
        // logical and top elements of stack with fals results.

        let mut cpu = set_up();
        Instruction::pushii(0).execute(&mut cpu);
        Instruction::pushii(0).execute(&mut cpu);
        Instruction::land.execute(&mut cpu);

        assert_eq!(0, cpu.popi());

        Instruction::pushii(1).execute(&mut cpu);
        Instruction::pushii(0).execute(&mut cpu);
        Instruction::land.execute(&mut cpu);

        assert_eq!(0, cpu.popi());

        Instruction::pushii(0).execute(&mut cpu);
        Instruction::pushii(1).execute(&mut cpu);
        Instruction::land.execute(&mut cpu);

        assert_eq!(0, cpu.popi());
    }
    #[test]
    fn land_5() {
        // truthy land

        let mut cpu = set_up();
        Instruction::pushii(1).execute(&mut cpu);
        Instruction::pushii(1).execute(&mut cpu);
        Instruction::land.execute(&mut cpu);

        assert_eq!(1, cpu.popi());
    }
    #[test]
    #[should_panic]
    fn land_6() {
        // Need two stackelements for land:

        let mut cpu = set_up();
        Instruction::pushii(1).execute(&mut cpu);
        Instruction::land.execute(&mut cpu);     //  panics.
    }

    #[test]
    fn lor_1() {
        // logical or top two stack elements.
        // false part of truth table.
        let mut cpu = set_up();
        Instruction::pushii(0).execute(&mut cpu);
        Instruction::lori(0).execute(&mut cpu);
        
        assert_eq!(0, cpu.popi());

    }
    #[test]
    fn lor_2() {
        // logcal or, truth parts of the table.

        let mut cpu = set_up();
        Instruction::pushii(1).execute(&mut cpu);
        Instruction::lori(1).execute(&mut cpu);
        
        assert_eq!(1, cpu.popi());

        Instruction::pushii(0).execute(&mut cpu);
        Instruction::lori(1).execute(&mut cpu);
        
        assert_eq!(1, cpu.popi());

        Instruction::pushii(1).execute(&mut cpu);
        Instruction::lori(0).execute(&mut cpu);
        
        assert_eq!(1, cpu.popi());
    }

    #[test]
    #[should_panic]
    fn lor_3() {
        // empty stack panics.

        let mut cpu = set_up();

        Instruction::lori(0).execute(&mut cpu);   // panics.
    }

    #[test]
    fn lor_4() {
        // logical or to 2 stack elements false.

        let mut cpu = set_up();
        Instruction::pushii(0).execute(&mut cpu);
        Instruction::pushii(0).execute(&mut cpu);
        Instruction::lor.execute(&mut cpu);
        assert_eq!(0, cpu.popi());

    }
    #[test]
    fn lor_5() {
        // truethy

        let mut cpu = set_up();

        Instruction::pushii(1).execute(&mut cpu);
        Instruction::pushii(1).execute(&mut cpu);
        Instruction::lor.execute(&mut cpu);
        assert_eq!(1, cpu.popi());

        Instruction::pushii(1).execute(&mut cpu);
        Instruction::pushii(0).execute(&mut cpu);
        Instruction::lor.execute(&mut cpu);
        assert_eq!(1, cpu.popi());

        Instruction::pushii(0).execute(&mut cpu);
        Instruction::pushii(1).execute(&mut cpu);
        Instruction::lor.execute(&mut cpu);
        assert_eq!(1, cpu.popi());
    }
    #[test]
    #[should_panic]
    fn lor_6() {
        // need 2 stack elements.

         let mut cpu = set_up();

        Instruction::pushii(1).execute(&mut cpu);
        Instruction::lor.execute(&mut cpu);    // panics.

    }

    #[test]
    fn lnot_1() {
        // logical not.

        let mut cpu = set_up();
        Instruction::pushii(0).execute(&mut cpu);
        Instruction::lnot.execute(&mut cpu);

        assert_eq!(1, cpu.popi());
    }
    #[test]
    fn lnot_2() {
        // logcal not -> false.

        let mut cpu = set_up();
        Instruction::pushii(1).execute(&mut cpu);
        Instruction::lnot.execute(&mut cpu);
        assert_eq!(0, cpu.popi());
    }
    
    #[test]
    fn jump_1() {
        // set the programcounter to the specified value.

        let mut cpu = set_up();
        Instruction::jmp(10).execute(&mut cpu);

        // putting tyhe CPU on the stack lets us inspect it:

 
        assert_eq!(10, pc(&mut cpu));
    }
    #[test]
    fn br_1() {
        // relative branch.

        let mut cpu = set_up();
        cpu.set_pc(10);      // start here.
        Instruction::br(10).execute(&mut cpu);
        assert_eq!(20, pc(&mut cpu));

        Instruction::br(-10).execute(&mut cpu);
        assert_eq!(10, pc(&mut cpu));
    }
    #[test]
    fn beq_1() {
        // branch taken.

        let mut cpu = set_up();
        cpu.set_pc(50);
        Instruction::pushii(0).execute(&mut cpu);
        Instruction::beq(10).execute(&mut cpu);

        assert_eq!(60, pc(&mut cpu));

        Instruction::pushii(0).execute(&mut cpu);
        Instruction::beq(-10).execute(&mut cpu);

        assert_eq!(50, pc(&mut cpu));
        
    }
    #[test]
    fn beq_2() {
        // branch not taken:

        let mut cpu = set_up();
        cpu.set_pc(50);


        Instruction::pushii(1).execute(&mut cpu);
        Instruction::beq(10).execute(&mut cpu);
        
        assert_eq!(50, pc(&mut cpu));
        
    }
    #[test]
    #[should_panic]
    fn beq_3() {
        // Requires a condition.
        let mut cpu = set_up();
        Instruction::beq(0).execute(&mut cpu);   // panics.
    }

    #[test]
    fn bne_1() {
        // branch if not 0 taken.

        let mut cpu = set_up();
        Instruction::jmp(10).execute(&mut cpu);
        Instruction::pushii(1).execute(&mut cpu);
        Instruction::bne(10).execute(&mut cpu);

        assert_eq!(20, pc(&mut cpu));

        Instruction::pushii(1).execute(&mut cpu);
        Instruction::bne(-10).execute(&mut cpu);

        assert_eq!(10, pc(&mut cpu));

    }
    #[test]
    fn bne_2() {
        // branch not taken.

        let mut cpu = set_up();
        Instruction::jmp(10).execute(&mut cpu);
        Instruction::pushii(0).execute(&mut cpu);

        Instruction::bne(100).execute(&mut cpu);

        assert_eq!(10, pc(&mut cpu));

    }
    #[test]
    #[should_panic]
    fn bne_3() {
        // panic with empty stack.

        let mut cpu = set_up();
        Instruction::jmp(100).execute(&mut cpu);

        Instruction::bne(100).execute(&mut cpu);  // panics.
    }

    #[test]
    fn bgt_1() {
        // branch taken for stack > 0:

        let mut cpu = set_up();
        Instruction::jmp(50).execute(&mut cpu);
        Instruction::pushii(1).execute(&mut cpu);
        Instruction::bgt(10).execute(&mut cpu);
    
        assert_eq!(60, pc(&mut cpu));

        Instruction::pushii(1).execute(&mut cpu);
        Instruction::bgt(-10).execute(&mut cpu);
        assert_eq!(50, pc(&mut cpu));
    }
    #[test]
    fn bgt_2()  {
        // branch not taken.

        let mut cpu = set_up();
        Instruction::jmp(10).execute(&mut cpu);
        Instruction::pushii(0).execute(&mut cpu);
        Instruction::bgt(10).execute(&mut cpu);
    
        assert_eq!(10, pc(&mut cpu));
    }
    #[test]
    #[should_panic]
    fn bgt_3() {
        let mut cpu = set_up();
        Instruction::bgt(100).execute(&mut cpu);  // panics.
    }

    #[test]
    fn blt_1() {
        // branch if top of stack < 0: - taken.

        let mut cpu  = set_up();
        Instruction::jmp(10).execute(&mut cpu);
        Instruction::pushii(-1).execute(&mut cpu);
        Instruction::blt(10).execute(&mut cpu);

        assert_eq!(20, pc(&mut cpu));

        Instruction::pushii(-1).execute(&mut cpu);
        Instruction::blt(-10).execute(&mut cpu);

        assert_eq!(10, pc(&mut cpu));
    }
    #[test]
    fn blt_2() {
        // branch not taken.

        let mut cpu  = set_up();
        Instruction::jmp(10).execute(&mut cpu);
        Instruction::pushii(0).execute(&mut cpu);
        Instruction::blt(100).execute(&mut cpu);

        assert_eq!(10, pc(&mut cpu));
    }
    #[test]
    #[should_panic]
    fn blt_3() {
        // blt panics if nothing on the stack.

        let mut cpu  = set_up();
        Instruction::jmp(100).execute(&mut cpu);
        Instruction::blt(100).execute(&mut cpu);  // panics.
    }

    #[test]
    fn call_1() {
        // check that the appropriate stuff is pushed with a call absolute.

        let mut cpu = set_up();
        Instruction::jmp(50).execute(&mut cpu);                 // pc = 50.
        // arrrange for the fp and ap to have some stuff we know:

        Instruction::pushii(100).execute(&mut cpu);
        cpu.pop_ap();                                    // ap <- 100
        Instruction::pushii(110).execute(&mut cpu);
        cpu.pop_fp();                                    // fp <- 110.

        Instruction::call(80).execute(&mut cpu);

        // the pc is 50, the right stuff is on the stack.

        assert_eq!(80, pc(&mut cpu));
        assert_eq!(50, cpu.popi());                         // return address.
        assert_eq!(100, cpu.popi());                        // ap.
        assert_eq!(110, cpu.popi());                        // fp.

    }
    #[test]
    #[should_panic]
    fn call_2() {

        // Jump off end of program store:

        let mut cpu = set_up();
        Instruction::call(10000).execute(&mut cpu);  // panics....
    }

    #[test]
    fn bsr_1() {
        // relative subroutine call..

        let mut cpu = set_up();
        Instruction::jmp(50).execute(&mut cpu);                 // pc = 50.
        // arrrange for the fp and ap to have some stuff we know:

        Instruction::pushii(100).execute(&mut cpu);
        cpu.pop_ap();                                    // ap <- 100
        Instruction::pushii(110).execute(&mut cpu);
        cpu.pop_fp();                                    // fp <- 110.

        Instruction::bsr(10).execute(&mut cpu);

        assert_eq!(60, pc(&mut cpu));
        assert_eq!(50, cpu.popi());                         // return address.
        assert_eq!(100, cpu.popi());                        // ap.
        assert_eq!(110, cpu.popi());                        // fp.
    }

    #[test]
    #[should_panic]
    fn bsr_3() {
        // branch off end off instruction store:

        let mut cpu = set_up();
        Instruction::bsr(10000).execute(&mut cpu);   // panics.
    }
    #[test]
    #[should_panic]
    fn bsr_4() {
        // branch off end off instruction store:

        let mut cpu = set_up();
        Instruction::bsr(-10000).execute(&mut cpu);   // panics.
    }

    // Indirect control transfers.

    #[test]
    fn jmpind_1() {
        let mut cpu = set_up();
        Instruction::pushii(12).execute(&mut cpu);      // indirect jump there.
        Instruction::jmpind.execute(&mut cpu);

        assert_eq!(12, pc(&mut cpu));

    }
    #[test]
    #[should_panic]
    fn jmpind_2() {
        // off end of program store.

        let mut cpu = set_up();
        Instruction::pushii(100).execute(&mut cpu);
        Instruction::jmpind.execute(&mut cpu);     // should panic.
    }

    #[test]
    fn brind_1() {
        let mut cpu = set_up();
        Instruction::pushii(10).execute(&mut cpu);    // relative to 10.
        cpu.pop_pc();
        Instruction::pushii(20).execute(&mut cpu);     // branch offset.
        Instruction::brind.execute(&mut cpu);
        assert_eq!(30, pc(&mut cpu));  

    }
    #[test]
    #[should_panic]
    fn brind_2() {
        let mut cpu = set_up();
    
        Instruction::pushii(10).execute(&mut cpu);    // relative to 10.
        cpu.pop_pc();
        Instruction::pushii(200).execute(&mut cpu);     // branch offset.
        Instruction::brind.execute(&mut cpu);
    }

    #[test]
    fn callind_1() {
        // indirect call subroutine.

        let mut cpu = set_up();
        Instruction::jmp(50).execute(&mut cpu);                 // pc = 50.
        // arrrange for the fp and ap to have some stuff we know:

        Instruction::pushii(100).execute(&mut cpu);
        cpu.pop_ap();                                    // ap <- 100
        Instruction::pushii(110).execute(&mut cpu);
        cpu.pop_fp();                                    // fp <- 110.

        // target address:

        Instruction::pushii(10).execute(&mut cpu);
        Instruction::callind.execute(&mut cpu);

        
        assert_eq!(10, pc(&mut cpu));
        assert_eq!(50, cpu.popi());                         // return address.
        assert_eq!(100, cpu.popi());                        // ap.
        assert_eq!(110, cpu.popi());                        // fp.

    }
    #[test]
    #[should_panic]
    fn callind_2() {
        // off end panics.

        let mut cpu = set_up();
        Instruction::pushii(110).execute(&mut cpu);
        Instruction::callind.execute(&mut cpu);
    }

    #[test]
    fn bsrind_1() {
        let mut cpu = set_up();
        Instruction::jmp(50).execute(&mut cpu);                 // pc = 50.
        // arrrange for the fp and ap to have some stuff we know:

        Instruction::pushii(100).execute(&mut cpu);
        cpu.pop_ap();                                    // ap <- 100
        Instruction::pushii(110).execute(&mut cpu);
        cpu.pop_fp();                                    // fp <- 110.

        // target address:

        Instruction::pushii(10).execute(&mut cpu);
        Instruction::bsrind.execute(&mut cpu);
        assert_eq!(60, pc(&mut cpu));
        assert_eq!(50, cpu.popi());                         // return address.
        assert_eq!(100, cpu.popi());                        // ap.
        assert_eq!(110, cpu.popi());                        // fp.

    }
    #[test]
    #[should_panic]
    fn bsrind_2() {
        let mut cpu = set_up();
        Instruction::jmp(50).execute(&mut cpu);                 // pc = 50.
        Instruction::pushii(50).execute(&mut cpu);
        Instruction::bsrind.execute(&mut cpu);                  // panic.
    }

    #[test]
    fn ret_1() {
        // return from a function.

        let mut cpu = set_up();

        Instruction::pushii(1).execute(&mut cpu);   // fp
        Instruction::pushii(2).execute(&mut cpu);  // ap.
        Instruction::pushii(30).execute(&mut cpu); // pc.

        Instruction::ret.execute(&mut cpu);

        assert_eq!(30, pc(&mut cpu));
        cpu.push_ap();
        assert_eq!(2, cpu.popi());
        cpu.push_fp();
        assert_eq!(1, cpu.popi());
    }
    #[test]
    fn retfunc_1() {
          let mut cpu = set_up();
        Instruction::pushii(1).execute(&mut cpu);   // fp
        Instruction::pushii(2).execute(&mut cpu);  // ap.
        Instruction::pushii(30).execute(&mut cpu); // pc.
        Instruction::pushii(1234).execute(&mut cpu);    // function value.

        Instruction::retfunc.execute(&mut cpu);

        assert_eq!(1234, cpu.popi());       // function value.
        assert_eq!(30, pc(&mut cpu));
        cpu.push_ap();
        assert_eq!(2, cpu.popi());
        cpu.push_fp();
        assert_eq!(1, cpu.popi());


    }

    #[test]
    fn swap_1() {
        // stop top  two stack elements.

        let mut cpu = set_up();
        Instruction::pushii(0x1234).execute(&mut cpu);
        Instruction::pushii(0x4321).execute(&mut cpu);

        Instruction::swap.execute(&mut cpu);

        assert_eq!(0x1234, cpu.popi());
        assert_eq!(0x4321, cpu.popi());
    }
    #[test]
    #[should_panic]
    fn swap_2() {
        // must be 2 stack items.

        let mut cpu = set_up();

        Instruction::pushii(0x4321).execute(&mut cpu);

        Instruction::swap.execute(&mut cpu);                // panic.
    }

    #[test]
    fn dup_1() {
        // Dup top element.

        let mut cpu = set_up();
        Instruction::pushii(0x1234).execute(&mut cpu);
        Instruction::dup.execute(&mut cpu);

        assert_eq!(0x1234, cpu.popi());
        assert_eq!(0x1234, cpu.popi());
    }
    #[test]
    #[should_panic]
    fn dup_2() {
        // must be something to dup.

        let mut cpu = set_up();
        Instruction::dup.execute(&mut cpu);
    }
}
#[cfg(test)]
mod iotests
{

    use super::*;
    use crate::cpu::CPU;

    #[test]
    #[ignore = "Interactive"]
    fn outch() {
        let mut cpu = CPU::new(100,100);
        Instruction::pushii(65).execute(&mut cpu);    // 'A'.
        Instruction::outchar.execute(&mut cpu);
    }
    #[test]
    #[ignore = "Interactive"]
    fn inch() {
        let mut cpu = CPU::new(100,100);
        Instruction::inchar.execute(&mut cpu);

        println!("got {}", cpu.popi());
    }

}