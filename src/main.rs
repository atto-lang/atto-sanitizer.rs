use std::io::{self, Read};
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
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut input = String::new();
    let result = io::stdin()
        .read_to_string(&mut input)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|_| run(&input, &args));
    match result {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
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
