mod input;
use std::io;
use std::process::ExitCode;

fn rows(input: &str) -> impl Iterator<Item = (usize, Vec<&str>)> {
    input.lines().enumerate().filter_map(|(i, line)| {
        let line = line.trim();
        (!line.is_empty() && !line.starts_with('#'))
            .then(|| (i + 1, line.split_ascii_whitespace().collect()))
    })
}

use std::collections::BTreeMap;
#[derive(Default)]
struct Loan {
    shared: usize,
    unique: bool,
}
fn run(input: &str, _args: &[String]) -> Result<String, String> {
    let mut live = BTreeMap::<&str, Loan>::new();
    let mut count = 0;
    for (line, f) in rows(input) {
        let [op, id] = f.as_slice() else {
            return Err(format!("line {line}: expected OP OBJECT"));
        };
        let invalid = || format!("line {line}: illegal {op} for {id}");
        if *op == "alloc" {
            if live.contains_key(id) {
                return Err(invalid());
            }
            live.insert(id, Loan::default());
        } else {
            let loan = live.get_mut(id).ok_or_else(invalid)?;
            match *op {
                "free" if loan.shared == 0 && !loan.unique => {
                    live.remove(id);
                }
                "read" if !loan.unique => {}
                "write" if loan.shared == 0 && !loan.unique => {}
                "borrow-shared" if !loan.unique => loan.shared += 1,
                "borrow-unique" if !loan.unique && loan.shared == 0 => loan.unique = true,
                "release-shared" if loan.shared > 0 => loan.shared -= 1,
                "release-unique" if loan.unique => loan.unique = false,
                _ => return Err(invalid()),
            }
        }
        count += 1;
    }
    Ok(format!("checked {count} events\n"))
}

fn main() -> ExitCode {
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().map_err(|_| "arguments must be UTF-8"))
        .collect::<Result<Vec<_>, _>>();
    let args = match args {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    if !args.is_empty() {
        eprintln!("unexpected arguments");
        return ExitCode::from(2);
    }
    let result = input::text(io::stdin().lock(), 1024 * 1024)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|input| run(&input, &args));
    match result {
        Ok(output) => {
            use std::io::Write;
            match std::io::stdout().lock().write_all(output.as_bytes()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("stdout: {error}");
                    ExitCode::from(2)
                }
            }
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() {
        assert_eq!(
            run(include_str!("../examples/input.txt"), &[]).unwrap(),
            "checked 8 events\n"
        );
    }
    #[test]
    fn rejects_bad_input() {
        assert!(run("alloc a\nborrow-shared a\nfree a", &[]).is_err());
    }
}
