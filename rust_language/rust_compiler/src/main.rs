use clap::Parser;
use anyhow::Result;
use std::fs;
use std::process::exit;
use std::path;
use std::io::Write;
use log::debug;
use log::info;
use log::error;
mod compilers;
mod interpreter;
mod op;
mod instr;
use crate::instr::Instr;
use crate::interpreter::{VM, decode_instructions, encode_instructions};

#[derive(Parser)]
struct Args {
    #[arg(long, default_value_t = false)]
    compile: bool,
    #[arg(long, default_value_t = false)]
    exec: bool,
    #[arg(long, default_value_t = false)]
    optimize: bool,
    #[arg(long, default_value_t = false)]
    decompile: bool,
    #[arg(long)]
    file: Option<String>,
}



fn main() {
    if let Err(err) = run(){
        error!("Error:{}", err);
        exit(1);
    }
}

fn run() -> anyhow::Result<()> {
    env_logger::builder()
        .filter_level(log::LevelFilter::max())
        .format(|buf, record| {
            let level = match record.level() {
                log::Level::Error => "\x1b[31mERROR\x1b[0m", // Red
                log::Level::Warn => "\x1b[33mWARN\x1b[0m",   // Yellow
                log::Level::Info => "\x1b[32mINFO\x1b[0m",   // Green
                log::Level::Debug => "\x1b[34mDEBUG\x1b[0m", // Blue
                log::Level::Trace => "\x1b[35mTRACE\x1b[0m", // Magenta
            };
            writeln!(buf, "{:14} | {}", level, record.args())
        })
        .init();
    info!("Starting MCL");
    let args = Args::parse();

    let mut bytecode = vec![];

    // Compile
    if args.compile {
        if let Some(filename) = args.file.as_deref() {
            if path::Path::new(&filename).extension() == Some(std::ffi::OsStr::new("mcl")) {
                bytecode = compilers::compile(&fs::read_to_string(filename)?)?
                    .into_iter()
                    .map(|instr| instr.to_u64())
                    .collect();
            } else {
                eprintln!("Error: Unsupported file extension for compilation.");
                exit(1);
            }
        } else {
            error!("Error: --file must be specified when using --compile");
            exit(1);
        }
    }

    // Execute
    if args.exec {
        if !args.compile {
            if let Some(file) = args.file.as_deref() {
                if path::Path::new(file).extension() == Some(std::ffi::OsStr::new("mcl")) {
                    error!("Error: Cannot execute an uncompiled file.");
                    exit(1);
                }
                bytecode = decode_instructions(fs::read(file)?)?
                    .into_iter()
                    .map(|instr| instr.to_u64())
                    .collect();
            } else {
                eprintln!("Error: --file must be specified.");
                exit(1);
            }
        }

        let  mut  vm = VM::new();
        vm.execute(bytecode)?;
    } else {
        // Save bytecode to a file
        if let Some(file) = args.file.as_deref() {
            let instrs: Vec<Instr> = bytecode.iter().map(|&b| Instr::from_u64(b)).collect();
            let mut new_file = fs::File::create(path::Path::new(file).with_extension("mclb"))?;
            new_file.write_all(encode_instructions(&instrs)?.as_slice())?;
        } else {
            error!("Error: --file must be specified for output.");
            exit(1);
        }
    }

    Ok(())
}
