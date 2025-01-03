use crate::instr::Instr;
use crate::op::Op;
use thiserror::Error;
use std::io::Write;
use log::debug;
use log::info;
use log::error;

#[derive(Debug, Clone)]
pub enum Value {
    Integer(i64),
}

impl Value {
    pub fn as_integer(&self) -> Result<i64, InterpreterError> {
        match self {
            Value::Integer(val) => Ok(*val),
            _ => Err(InterpreterError::InvalidType(
                Value::Integer(0), 
                self.clone(),
            )),
        }
    }
}
#[derive(Debug)]
struct Stack {
    data: Vec<Value>,
}

impl Stack {
    fn new() -> Self {
        Self { data: Vec::new() }
    }

    fn push(&mut self, value: Value) {
        self.data.push(value);
    }

    fn pop(&mut self) -> Option<Value> {
        self.data.pop()
    }

    fn peek(&self) -> Option<&Value> {
        self.data.last()
    }

    fn back_mut(&mut self) -> Option<&mut Value> {
        self.data.last_mut()
    }

    fn back(&self) -> Option<&Value> {
        self.peek()
    }

    fn push_back(&mut self, value: Value) {
        self.push(value);
    }
}

pub struct VM {
    stack: Stack,
    bytecode: Vec<u64>,
}

#[derive(Debug, Error)]
pub enum InterpreterError {
    #[error("Invalid number of bytes: {0} (must be divisible by 8)")]
    InvalidNumberOfBytes(usize),

    #[error("Stack empty")]
    StackEmpty,

    #[error("Invalid type: Expected {0:?}, got {1:?}")]
    InvalidType(Value, Value),

    #[error("Division by zero")]
    DivByZero,

    #[error("Modulo by zero")]
    ModByZero,
}

impl VM {
    pub fn new() -> Self {
        Self {
            stack: Stack::new(),
            bytecode: Vec::new(),
        }
    }

    pub fn execute(&mut self, bytecode: Vec<u64>) -> anyhow::Result<()> {
        let mut pc = 0;
        self.bytecode = bytecode;

        while pc < self.bytecode.len() {
            let raw_instr = self.bytecode[pc];
            let mut next_pc = pc + 1;
            let instr = Instr::from_u64(raw_instr);
            debug!(">>stack:(bottom) {:?} (top)", self.stack);

            match instr.op {
                Op::Push => {
                    debug!("> Push {}", instr.value);
                    self.stack.push(Value::Integer(instr.value as i64));
                }
                Op::Pop => {
                    println!("> Pop");
                    if self.stack.pop().is_none() {
                        return Err(InterpreterError::StackEmpty.into());
                    }
                }
                Op::Inc => {
                    println!("> Inc");
                    self.transform_top_integer(|a| *a += 1)?;
                }
                Op::Mul => {
                    println!("> Mul");
                    self.transform_top_two_integers(|a, b| Ok(a * b))?;
                }
                Op::Div => {
                    println!("> Div");
                    self.transform_top_two_integers(|a, b| {
                        if b == 0 {
                            Err(InterpreterError::DivByZero)
                        } else {
                            Ok(a / b)
                        }
                    })?;
                }
                Op::Mod => {
                    println!("> Mod");
                    self.transform_top_two_integers(|a, b| {
                        if b == 0 {
                            Err(InterpreterError::ModByZero)
                        } else {
                            Ok(a % b)
                        }
                    })?;
                }
                Op::Add => {
                    println!("> Add");
                    self.transform_top_two_integers(|a, b| Ok(a + b))?;
                }
                Op::Dup => {
                    println!("> Dup");
                    if let Some(top) = self.stack.back() {
                        self.stack.push_back(top.clone());
                    } else {
                        return Err(InterpreterError::StackEmpty.into());
                    }
                }
                Op::Print => {
                    println!("> Print");
                    if let Some(Value::Integer(val)) = self.stack.peek() {
                        println!("{}", val);
                    } else {
                        return Err(InterpreterError::StackEmpty.into());
                    }
                }
                Op::Halt => {
                    println!("> Halt");
                    return Ok(());
                }
                Op::Jmp => {
                    println!("> Jmp");
                    next_pc = instr.value as usize;
                }
                _ => todo!("Op::{:?}", instr.op),
            }

            pc = next_pc;
        }

        Ok(())
    }

    fn pop_stack_top(&mut self) -> Result<Value, InterpreterError> {
        self.stack.pop().ok_or(InterpreterError::StackEmpty)
    }

    fn transform_top_two_integers(
        &mut self,
        f: impl Fn(i64, i64) -> Result<i64, InterpreterError>,
    ) -> Result<(), InterpreterError> {
        let b = self.pop_stack_top()?.as_integer()?;
        let a = self.pop_stack_top()?.as_integer()?;
        self.stack.push(Value::Integer(f(a, b)?));
        Ok(())
    }

    fn transform_top_integer(
        &mut self,
        f: impl Fn(&mut i64),
    ) -> Result<(), InterpreterError> {
        if let Some(Value::Integer(ref mut top)) = self.stack.back_mut() {
            Ok(f(top))
        } else {
            Err(InterpreterError::StackEmpty)
        }
    }
}

const INSTR_SIZE: usize = 8;

pub fn decode_instructions(bytes: Vec<u8>) -> anyhow::Result<Vec<Instr>> {
    if bytes.len() % INSTR_SIZE != 0 {
        return Err(InterpreterError::InvalidNumberOfBytes(bytes.len()).into());
    }
    let mut result = Vec::with_capacity(bytes.len() / INSTR_SIZE);

    for n in 0..(bytes.len() / INSTR_SIZE) {
        let mut bytes8 = [0; 8];
        bytes8.copy_from_slice(&bytes[n * INSTR_SIZE..(n + 1) * INSTR_SIZE]);
        result.push(Instr::from_u64(u64::from_be_bytes(bytes8)));
    }

    Ok(result)
}

pub fn encode_instructions(bytecode: &[Instr]) -> anyhow::Result<Vec<u8>> {
    let mut result = Vec::with_capacity(bytecode.len() * INSTR_SIZE);
    for instr in bytecode {
        let encoded = &instr.to_u64();
        result.extend_from_slice(&encoded.to_be_bytes());
    }

    Ok(result)
}
