use crate::op::Op;

#[derive(Debug)]
pub struct Instr {
    pub op: Op,
    pub value: u64,
}

impl Instr {
    pub fn to_u64(&self) -> u64 {
        ((self.op.to_u64() & 0xFF) << 56) | self.value
    }

    pub fn from_u64(value: u64) -> Self {
        let op = Op::from_u64((value >> 56) & 0xFF).expect("Invalid Op code");
        let val = value & 0x00FF_FFFF_FFFF_FFFF;
        Instr { op, value: val }
    }
}
