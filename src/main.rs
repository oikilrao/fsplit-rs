use std::env;
use std::fs;
use std::io::{self, Read};
use std::process::ExitCode;

use fsplit::splitter::{quote_field, split_records, SplitError};

const USAGE: &str = "\
fsplit - split delimited records with quoted fields

usage: fsplit [options] [file]

options:
  -d, --delim <char>   field delimiter (default: ,)
  -o, --output <mode>  plain | quoted (default: plain)
  -h, --help           show this message
";

struct Options {
    delim: char,
    quoted: bool,
    path: Option<String>,
}

fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut opts = Options {
        delim: ',',
        quoted: false,
        path: None,
    };
    let mut idx = 0;

    while idx < args.len() {
        let arg = args[idx].as_str();
        match arg {
            "-d" | "--delim" => {
                idx += 1;
                let raw = args.get(idx).ok_or("missing value for --delim")?;
                opts.delim = single_char(raw)?;
            }
            "-o" | "--output" => {
                idx += 1;
                let raw = args.get(idx).ok_or("missing value for --output")?;
                opts.quoted = match raw.as_str() {
                    "plain" => false,
                    "quoted" => true,
                    other => return Err(format!("unknown output mode: {other}")),
                };
            }
            other if other.starts_with('-') && other.len() > 1 => {
                return Err(format!("unknown flag: {other}"));
            }
            other => opts.path = Some(other.to_string()),
        }
        idx += 1;
    }

    Ok(opts)
}

fn single_char(raw: &str) -> Result<char, String> {
    let mut chars = raw.chars();
    match (chars.next(), chars.next()) {
        (Some(ch), None) => Ok(ch),
        _ => Err(format!("delimiter must be one character, got {raw:?}")),
    }
}

fn read_input(path: &Option<String>) -> io::Result<String> {
    match path {
        Some(p) => fs::read_to_string(p),
        None => {
            let mut buf = String::new();
            io::stdin().read_to_string(&mut buf)?;
            Ok(buf)
        }
    }
}

fn render(rows: &[Vec<String>], delim: char, quoted: bool) -> String {
    let mut out = String::new();
    for row in rows {
        let cells: Vec<String> = row
            .iter()
            .map(|field| {
                if quoted {
                    quote_field(field, delim)
                } else {
                    field.clone()
                }
            })
            .collect();
        out.push_str(&cells.join(&delim.to_string()));
        out.push('\n');
    }
    out
}

fn describe(err: SplitError) -> String {
    format!("fsplit: {err}")
}

fn run(args: &[String]) -> Result<(), String> {
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        print!("{USAGE}");
        return Ok(());
    }

    let opts = parse_args(args)?;
    let input = read_input(&opts.path).map_err(|err| err.to_string())?;
    let rows = split_records(&input, opts.delim).map_err(describe)?;
    print!("{}", render(&rows, opts.delim, opts.quoted));
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}
