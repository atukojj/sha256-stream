mod cli;
mod sha256;

use std::fs::File;
use std::io::{self, Read};
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut raw = std::env::args();
    let program = raw.next().unwrap_or_else(|| String::from("sha256s"));
    let args: Vec<String> = raw.collect();

    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        println!("{}", cli::usage(&program));
        return ExitCode::SUCCESS;
    }

    let opts = match cli::parse(args) {
        Ok(opts) => opts,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };

    match run(&opts) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}

fn run(opts: &cli::Options) -> io::Result<()> {
    let mut hasher = sha256::Sha256::new();

    if opts.path == "-" {
        let stdin = io::stdin();
        let mut lock = stdin.lock();
        pump(&mut lock, &mut hasher, opts.chunk)?;
    } else {
        let mut file = File::open(&opts.path)?;
        pump(&mut file, &mut hasher, opts.chunk)?;
    }

    let digest = hasher.finalize();
    println!("{}  {}", sha256::hex(&digest), opts.path);
    Ok(())
}

fn pump<R: Read>(reader: &mut R, hasher: &mut sha256::Sha256, chunk: usize) -> io::Result<()> {
    let mut buffer = vec![0u8; chunk.max(1)];
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(())
}
