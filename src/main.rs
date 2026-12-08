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


const MAX_ACTORS: usize = 64;
type Clock = [u32; MAX_ACTORS];

#[derive(Clone)]
struct Access {
    clock: Clock,
    line: usize,
    actor: usize,
}

fn races(input: &str) -> Result<String, String> {
    let mut actors = BTreeMap::<&str, usize>::new();
    let mut clocks = Vec::<Clock>::new();
    let mut signals = BTreeMap::<&str, Option<Clock>>::new();
    let mut accesses = BTreeMap::<(&str, usize, bool), Access>::new();
    let mut first = None;
    let mut count = 0usize;
    for (line, f) in rows(input) {
        let [op, actor, key] = f.as_slice() else {
            return Err(format!("line {line}: expected OP ACTOR KEY"));
        };
        if !matches!(*op, "read" | "write" | "release" | "acquire") {
            return Err(format!("line {line}: unsupported event"));
        }
        count += 1;
        if count > 65_536 {
            return Err("event budget exceeded".into());
        }
        let id = if let Some(&id) = actors.get(actor) {
            id
        } else {
            if clocks.len() == MAX_ACTORS {
                return Err("actor budget exceeded".into());
            }
            let id = clocks.len();
            actors.insert(actor, id);
            clocks.push([0; MAX_ACTORS]);
            id
        };
        if *op == "acquire" {
            let signal = signals.get_mut(key).and_then(Option::take)
                .ok_or_else(|| format!("line {line}: acquire without live release"))?;
            for (local, remote) in clocks[id].iter_mut().zip(signal) {
                *local = (*local).max(remote);
            }
        }
        clocks[id][id] += 1;
        if *op == "release" {
            // Keys are unique handoff identities, not reusable lock names.
            if signals.contains_key(key) {
                return Err(format!("line {line}: reused release identity"));
            }
            signals.insert(key, Some(clocks[id]));
        } else if matches!(*op, "read" | "write") {
            let write = *op == "write";
            // The most recent access of each kind by a given actor dominates
            // earlier same-kind accesses by that actor in program order.
            if first.is_none() {
                for other in 0..clocks.len() {
                    if other == id { continue; }
                    for other_write in [false, true] {
                        if !write && !other_write { continue; }
                        if let Some(previous) = accesses.get(&(*key, other, other_write)) {
                            let ordered = previous.clock.iter().zip(clocks[id])
                                .all(|(a, b)| *a <= b);
                            if !ordered {
                                first = Some(format!("data race: location {key}, lines {} and {line}, actors {} and {id}\n",
                                    previous.line, previous.actor));
                                break;
                            }
                        }
                    }
                    if first.is_some() { break; }
                }
            }
            accesses.insert((*key, id, write), Access {
                clock: clocks[id], line, actor: id
            });
        }
    }
    Ok(first.unwrap_or_else(|| format!("no data race observed in supplied trace: {count} events\n")))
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
    if !args.is_empty() && args != ["--race"] {
        eprintln!("unexpected arguments");
        return ExitCode::from(2);
    }
    let result = input::text(io::stdin().lock(), 1024 * 1024)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|input| if args.is_empty() { run(&input, &args) } else { races(&input) });
    match result {
        Ok(output) => {
            use std::io::Write;
            match std::io::stdout().lock().write_all(output.as_bytes()) {
                Ok(()) => { if !args.is_empty() && output.starts_with("data race:") { ExitCode::from(1) } else { ExitCode::SUCCESS } },
                Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => {
                    if args.is_empty() { ExitCode::SUCCESS } else { ExitCode::from(2) }
                },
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
    fn race_witness_and_handoff() {
        assert!(races("write a x\nread b x").unwrap().starts_with("data race:"));
        assert!(races("read a x\nread b x").unwrap().starts_with("no data race"));
        assert!(races("write a x\nrelease a msg\nacquire b msg\nread b x").unwrap().starts_with("no data race"));
        assert!(races("write a x\nrelease a msg\nacquire b msg\nrelease b other\nacquire c other\nwrite c x").unwrap().starts_with("no data race"));
        assert!(races("write a x\nread b x\nacquire c missing").is_err());
        assert!(races("release a m\nrelease b m").is_err());
        assert!(races("write a x\nread b y").unwrap().starts_with("no data race"));
        assert!(races("read a x\nwrite b x").unwrap().starts_with("data race:"));
    }

    #[test]
    fn rejects_recycled_handoff_identity() {
        assert!(races("release a m\nacquire b m\nrelease a m").is_err());
        assert!(races("release a m\nacquire b m\nacquire b m").is_err());
    }
    // Oracle uses the explicit event DAG, not vector clocks.
    #[test]
    fn exhaustive_event_dag_oracle() {
        let alphabet = [
            ("read", "a", "x"), ("write", "a", "x"),
            ("read", "b", "x"), ("write", "b", "x"),
            ("release", "a", "ab"), ("acquire", "b", "ab"),
            ("release", "b", "ba"), ("acquire", "a", "ba"),
        ];
        for mut code in 0usize..8usize.pow(5) {
            let mut input = String::new();
            let mut trace = Vec::new();
            let mut hb = [[false; 5]; 5];
            let mut releases = BTreeMap::new();
            let mut valid = true;
            for i in 0..5 {
                let (op, actor, key) = alphabet[code % 8];
                code /= 8;
                input.push_str(&format!("{op} {actor} {key}\n"));
                for (j, &(_, prev_actor, _)) in trace.iter().enumerate() {
                    hb[j][i] = prev_actor == actor;
                }
                if op == "release" {
                    if releases.insert(key, Some(i)).is_some() { valid = false; }
                } else if op == "acquire" {
                    if let Some(j) = releases.get_mut(key).and_then(Option::take) {
                        hb[j][i] = true;
                    } else { valid = false; }
                }
                trace.push((op, actor, key));
            }
            let got = races(&input);
            if !valid {
                assert!(got.is_err(), "{input}");
                continue;
            }
            for k in 0..5 {
                for i in 0..5 {
                    for j in 0..5 {
                        let via = hb[i][k] && hb[k][j];
                        hb[i][j] |= via;
                    }
                }
            }
            let mut conflict = false;
            for i in 0..5 {
                for j in i+1..5 {
                    let (a, ta, ka) = trace[i];
                    let (b, tb, kb) = trace[j];
                    conflict |= ta != tb && ka == kb &&
                        matches!(a, "read" | "write") &&
                        matches!(b, "read" | "write") &&
                        (a == "write" || b == "write") && !hb[i][j];
                }
            }
            assert_eq!(got.unwrap().starts_with("data race:"), conflict, "{input}");
        }
    }
    #[test]
    fn rejects_bad_input() {
        assert!(run("alloc a\nborrow-shared a\nfree a", &[]).is_err());
    }
}

#[cfg(test)]
mod three_actor_hb_regressions {
    use super::*;

    #[test]
    fn three_actor_trace_verdict_matches_event_graph() {
        let alphabet = [
            ("read", "a", "x"), ("write", "a", "x"),
            ("read", "b", "x"), ("write", "b", "x"),
            ("read", "c", "x"), ("write", "c", "x"),
            ("release", "a", "ab"), ("acquire", "b", "ab"),
            ("release", "b", "bc"), ("acquire", "c", "bc"),
            ("release", "c", "ca"), ("acquire", "a", "ca"),
        ];
        let access = |op| matches!(op, "read" | "write");
        for mut code in 0..12_usize.pow(5) {
            let mut trace = Vec::new();
            let mut input = String::new();
            let mut hb = [[false; 5]; 5];
            let mut signals = BTreeMap::new();
            let mut valid = true;
            for i in 0..5 {
                let (op, actor, key) = alphabet[code % 12];
                code /= 12;
                input.push_str(&format!("{op} {actor} {key}\n"));
                for (j, &(_, previous_actor, _)) in trace.iter().enumerate() {
                    hb[j][i] = previous_actor == actor;
                }
                if op == "release" {
                    if signals.insert(key, Some(i)).is_some() {
                        valid = false;
                    }
                } else if op == "acquire" {
                    if let Some(j) = signals.get_mut(key).and_then(Option::take) {
                        hb[j][i] = true;
                    } else {
                        valid = false;
                    }
                }
                trace.push((op, actor, key));
            }
            let actual = races(&input);
            if !valid {
                assert!(actual.is_err(), "{input}");
                continue;
            }
            for k in 0..5 {
                for i in 0..5 {
                    for j in 0..5 {
                        let via = hb[i][k] && hb[k][j];
                        hb[i][j] |= via;
                    }
                }
            }
            let mut conflict = false;
            for i in 0..5 {
                for j in i+1..5 {
                    let (a, ta, ka) = trace[i];
                    let (b, tb, kb) = trace[j];
                    conflict |= ta != tb && ka == kb && access(a) && access(b)
                        && (a == "write" || b == "write") && !hb[i][j];
                }
            }
            assert_eq!(actual.unwrap().starts_with("data race:"), conflict, "{input}");
        }
    }
}
