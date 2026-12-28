//! Contains the instruction definitions and code to execute them.
//! 
//! 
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