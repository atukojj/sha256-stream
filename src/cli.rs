//! Argument handling for the binary.

/// Default number of bytes requested from the reader per call.
pub const DEFAULT_CHUNK: usize = 65536;

/// Everything the binary needs to start hashing.
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    pub path: String,
    pub chunk: usize,
}

/// Parse the arguments that follow the program name.
pub fn parse<I>(args: I) -> Result<Options, String>
where
    I: IntoIterator<Item = String>,
{
    let mut path: Option<String> = None;
    let mut chunk = DEFAULT_CHUNK;
    let mut iter = args.into_iter();

    while let Some(arg) = iter.next() {
        if arg == "--chunk" {
            let value = iter.next().ok_or_else(|| String::from("--chunk needs a value"))?;
            let parsed = value
                .parse::<usize>()
                .map_err(|_| format!("invalid chunk size: {value}"))?;
            if parsed == 0 {
                return Err(String::from("chunk size must be greater than zero"));
            }
            chunk = parsed;
        } else if arg.starts_with('-') && arg != "-" {
            return Err(format!("unknown flag: {arg}"));
        } else if path.is_some() {
            return Err(String::from("only one input path is supported"));
        } else {
            path = Some(arg);
        }
    }

    Ok(Options {
        path: path.unwrap_or_else(|| String::from("-")),
        chunk,
    })
}

/// Short help text, using the program name the caller was started with.
pub fn usage(program: &str) -> String {
    let mut text = format!("usage: {program} [FILE] [--chunk N]\n\n");
    text.push_str("Hash FILE, or standard input when FILE is - or omitted.\n\n");
    text.push_str("Options:\n");
    text.push_str("  --chunk N   bytes per read call (default 65536)\n");
    text.push_str("  -h, --help  show this message\n");
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn defaults_to_stdin() {
        let opts = parse(Vec::<String>::new()).unwrap();
        assert_eq!(opts.path, "-");
        assert_eq!(opts.chunk, DEFAULT_CHUNK);
    }

    #[test]
    fn reads_chunk_flag() {
        let opts = parse(args(&["--chunk", "4096", "orders.csv"])).unwrap();
        assert_eq!(opts.chunk, 4096);
        assert_eq!(opts.path, "orders.csv");
    }

    #[test]
    fn rejects_zero_chunk() {
        assert!(parse(args(&["--chunk", "0"])).is_err());
    }

    #[test]
    fn rejects_unknown_flag() {
        assert!(parse(args(&["--fast"])).is_err());
    }
}
