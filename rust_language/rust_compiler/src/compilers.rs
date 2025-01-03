use crate::op::Op;
use anyhow::{Result, anyhow};
use crate::instr::Instr;
use std::collections::HashMap;

#[derive(Debug)]
pub enum Token {
    Op(Op),
    Value(i64),
    Label(String),
    Unknown(String),
}

#[derive(Debug)]
pub enum AbstractValue {
    None,
    Integer(i64),
    Label(String),
}

#[derive(Debug)]
pub struct AbstractInstr {
    pub op: Op,
    pub value: AbstractValue,
}

pub fn tokenize(content: &str) -> Result<Vec<Token>> {
    let tokens: Vec<Token> = content
        .lines()
        .flat_map(|line| line.split_whitespace())
        .filter(|raw_token| !raw_token.trim().is_empty())
        .map(|raw_token| match raw_token {
            "push" => Token::Op(Op::Push),
            "pop" => Token::Op(Op::Pop),
            "print" => Token::Op(Op::Print),
            "add" => Token::Op(Op::Add),
            "inc" => Token::Op(Op::Inc),
            "dec" => Token::Op(Op::Dec),
            "sub" => Token::Op(Op::Sub),
            "mul" => Token::Op(Op::Mul),
            "div" => Token::Op(Op::Div),
            "mod" => Token::Op(Op::Mod),
            "halt" => Token::Op(Op::Halt),
            "dup" => Token::Op(Op::Dup),
            "swap" => Token::Op(Op::Swap),
            "clear" => Token::Op(Op::Clear),
            "over" => Token::Op(Op::Over),
            "je" => Token::Op(Op::Je),
            "jn" => Token::Op(Op::Jn),
            "jg" => Token::Op(Op::Jg),
            "jl" => Token::Op(Op::Jl),
            "jge" => Token::Op(Op::Jge),
            "jle" => Token::Op(Op::Jle),
            "jmp" => Token::Op(Op::Jmp),
            "jz" => Token::Op(Op::Jz),
            "jnz" => Token::Op(Op::Jnz),
            val => {
                if let Ok(int) = val.parse::<i64>() {
                    Token::Value(int)
                } else if val.starts_with(':') {
                    Token::Label(val.strip_prefix(':').unwrap().to_string())
                } else {
                    Token::Unknown(val.to_string())
                }
            }
        })
        .collect();

    for token in &tokens {
        if let Token::Unknown(val) = token {
            return Err(anyhow!("Unexpected token: '{}'", val));
        }
    }
    Ok(tokens)
}

fn compile_to_instrs(tokens: &[Token]) -> Result<Vec<Instr>> {
    let mut abstract_instrs: Vec<AbstractInstr> = Vec::new();
    let mut labels: HashMap<String, usize> = HashMap::new();
    let mut tail = tokens;

    while !tail.is_empty() {
        match tail {
            [Token::Label(name), rest @ ..] => {
                if labels.contains_key(name) {
                    return Err(anyhow!("Label '{}' defined more than once", name));
                }
                labels.insert(name.clone(), abstract_instrs.len());
                tail = rest;
            }
            [Token::Op(op), rest @ ..] if *op < Op::Push => {
                abstract_instrs.push(AbstractInstr {
                    op: *op,
                    value: AbstractValue::None,
                });
                tail = rest;
            }
            [Token::Op(op), Token::Value(value), rest @ ..] if *op >= Op::Push => {
                abstract_instrs.push(AbstractInstr {
                    op: *op,
                    value: AbstractValue::Integer(*value),
                });
                tail = rest;
            }
            [Token::Op(op), Token::Label(label), rest @ ..] if *op > Op::Push => {
                abstract_instrs.push(AbstractInstr {
                    op: *op,
                    value: AbstractValue::Label(label.clone()),
                });
                tail = rest;
            }
            _ => return Err(anyhow!("Invalid token sequence in compilation: {:?}", tail)),
        }
    }

    for instr in &mut abstract_instrs {
        if let AbstractInstr {
            value: AbstractValue::Label(label),
            ..
        } = instr
        {
            if let Some(&addr) = labels.get(label) {
                instr.value = AbstractValue::Integer(addr as i64);
            } else {
                return Err(anyhow!("Label '{}' not defined", label));
            }
        }
    }

    let instrs = abstract_instrs
        .into_iter()
        .map(|abstract_instr| Instr {
            op: abstract_instr.op,
            value: match abstract_instr.value {
                AbstractValue::Integer(value) => value as u64,
                AbstractValue::None => 0,
                AbstractValue::Label(_) => unreachable!(),
            },
        })
        .collect();

    Ok(instrs)
}

pub fn compile(content: &str) -> Result<Vec<Instr>> {
    let tokens = tokenize(content)?;
    println!("Tokens: {:#?}", tokens);
    let instrs = compile_to_instrs(&tokens)?;
    println!("Instructions: {:#?}", instrs);
    Ok(instrs)
}
