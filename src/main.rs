use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};

use clap::Parser;

#[derive(Parser)]
struct Args {
    app_name: String,

    #[arg(short, long)]
    input: Option<String>,

    #[arg(short, long, default_value = "/dev/kmsg")]
    output: String,
}

fn run(app: &str, input: &mut dyn Read, output: &mut dyn Write) {
    let mut buf = [0u8; 8192];
    let mut newlog = true;
    let prefix = format!("{}: ", app);
    let prefix_bytes = prefix.as_bytes();
    loop {
        match input.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                let chunk = &buf[..n];
                let mut start = 0;
                for i in 0..n {
                    if newlog {
                        output.write_all(prefix_bytes).unwrap();
                        newlog = false;
                    }
                    if chunk[i] == b'\n' {
                        output.write_all(&chunk[start..=i]).unwrap();
                        start = i + 1;
                        newlog = true;
                    }
                }
                if start < n {
                    if newlog {
                        output.write_all(prefix_bytes).unwrap();
                        newlog = false;
                    }
                    output.write_all(&chunk[start..n]).unwrap();
                }
            }
            Err(e) => eprintln!("log-rs: {e}"),
        }
    }
}

fn main() {
    let args = Args::parse();

    let mut input: Box<dyn Read> = match &args.input {
        Some(path) => match File::open(path) {
            Ok(f) => Box::new(f),
            Err(e) => {
                eprintln!("log-rs: failed to open {}: {e}", path);
                return;
            }
        },
        None => Box::new(io::stdin()),
    };

    let mut output: Box<dyn Write> = match OpenOptions::new()
        .write(true)
        .append(true)
        .create(true)
        .open(&args.output)
    {
        Ok(f) => Box::new(f),
        Err(e) => {
            eprintln!("log-rs: failed to open {}: {e}", &args.output);
            return;
        }
    };

    run(&args.app_name, &mut *input, &mut *output);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn run_test(app: &str, input: &[u8]) -> String {
        let mut input = Cursor::new(input);
        let mut output = Vec::new();
        run(app, &mut input, &mut output);
        String::from_utf8(output).unwrap()
    }

    #[test]
    fn single_line() {
        assert_eq!(run_test("app", b"hello\n"), "app: hello\n");
    }

    #[test]
    fn two_lines() {
        assert_eq!(
            run_test("app", b"line1\nline2\n"),
            "app: line1\napp: line2\n"
        );
    }

    #[test]
    fn no_trailing_newline() {
        assert_eq!(run_test("app", b"hello"), "app: hello");
    }

    #[test]
    fn empty_input() {
        assert_eq!(run_test("app", b""), "");
    }

    #[test]
    fn empty_lines() {
        assert_eq!(
            run_test("app", b"\n\n"),
            "app: \napp: \n"
        );
    }

    #[test]
    fn newline_only() {
        assert_eq!(run_test("app", b"\n"), "app: \n");
    }

    #[test]
    fn mixed_empty_and_content() {
        assert_eq!(
            run_test("app", b"hello\n\nworld\n"),
            "app: hello\napp: \napp: world\n"
        );
    }

    #[test]
    fn no_trailing_newline_multiline() {
        assert_eq!(
            run_test("app", b"line1\nline2"),
            "app: line1\napp: line2"
        );
    }

    #[test]
    fn long_app_name() {
        assert_eq!(
            run_test("my-long-app-name", b"hello\n"),
            "my-long-app-name: hello\n"
        );
    }

    #[test]
    fn binary_data_between_newlines() {
        let input = vec![0xff, 0x00, 0x80, b'\n', 0xfe, b'\n'];
        let mut cursor = Cursor::new(&input);
        let mut output = Vec::new();
        run("app", &mut cursor, &mut output);
        let mut expected = Vec::new();
        expected.extend_from_slice(b"app: ");
        expected.extend_from_slice(&[0xff, 0x00, 0x80, b'\n']);
        expected.extend_from_slice(b"app: ");
        expected.extend_from_slice(&[0xfe, b'\n']);
        assert_eq!(output, expected);
    }
}
