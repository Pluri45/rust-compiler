use strum::FromRepr;

#[derive(Debug, FromRepr, Clone, Copy, PartialEq, PartialOrd)] 
#[repr(u8)]
pub enum Op {
    Push = 0x01,
    Pop = 0x02,
    Print = 0x03,
    Add,
    Inc,
    Dec,
    Sub,
    Mul,
    Div,
    Mod,
    Halt,
    Dup,
    Dup2,
    Swap,
    Clear,
    Over,
    Je,
    Jn,
    Jg,
    Jl,
    Jge,
    Jle,
    Jmp,
    Jz,
    Jnz,
  

}

impl Op {
    pub fn to_u64(self) -> u64 {
        self as u64
    }

    pub fn from_u64(value: u64) -> Option<Self> {
        Op::from_repr(value as u8)
    }
}
