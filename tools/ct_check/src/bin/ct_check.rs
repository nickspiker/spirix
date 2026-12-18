//! Compiles the probes to assembly for each target and fails if any of them could execute different instructions for different inputs.
//!
//! A probe passes when neither it nor any function it calls has a hardware divide (variable latency on most cores), an indirect call, a call out of the file, or a conditional branch. A function whose name says it holds a counted loop (a probe named `*_loop`, or a divide or square root kernel it calls) is allowed one conditional branch: the loop's back edge, whose count is the fraction width and not a value. (That the one branch tests the counter is read by eye; it is printed for that.)
//!
//! Run from this directory: `cargo run --release --bin ct_check`. The targets have to be installed (`rustup target add`).

use std::collections::BTreeMap;
use std::process::Command;

const TARGETS: [&str; 3] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-apple-darwin",
    "aarch64-linux-android",
];

#[derive(Default)]
struct Function {
    instructions: usize,
    branches: Vec<String>,
    callees: Vec<String>,
    /// Hardware divides and calls with no named target.
    forbidden: Vec<String>,
}

fn conditional_branch(x86: bool, m: &str) -> bool {
    if x86 {
        m.starts_with('j') && !m.starts_with("jmp") || m.starts_with("loop")
    } else {
        m.starts_with("b.") || matches!(m, "cbz" | "cbnz" | "tbz" | "tbnz")
    }
}

fn divide(x86: bool, m: &str) -> bool {
    if x86 {
        m.starts_with("div") || m.starts_with("idiv")
    } else {
        matches!(m, "udiv" | "sdiv")
    }
}

/// The symbol a call or tail jump names, `None` for a register target.
fn target_symbol(operand: &str) -> Option<String> {
    let operand = operand.trim().trim_start_matches('*');
    if operand.starts_with('%') || operand.starts_with('x') && operand[1..].chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let end = operand.find(|c| c == '@' || c == '(').unwrap_or(operand.len());
    Some(operand[..end].trim_start_matches('_').to_string())
}

fn parse(x86: bool, assembly: &str) -> BTreeMap<String, Function> {
    let mut functions: BTreeMap<String, Function> = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in assembly.lines() {
        if let Some(label) = line.strip_suffix(':') {
            // A function's label starts the line; a block's label is local (`.L…` or `L…`).
            if !label.starts_with(char::is_whitespace) && !label.starts_with(".L") && !label.starts_with('L') {
                let name = label.trim_start_matches('_').to_string();
                functions.insert(name.clone(), Function::default());
                current = Some(name);
            }
            continue;
        }
        let Some(name) = &current else { continue };
        let text = line.trim();
        let mut words = text.split_whitespace();
        let m = words.next().unwrap_or("");
        if m == ".cfi_endproc" {
            current = None;
            continue;
        }
        if m.is_empty() || m.starts_with('.') || m.starts_with('#') || m.starts_with(';') {
            continue;
        }
        let function = functions.get_mut(name).unwrap();
        function.instructions += 1;
        let operand = words.collect::<Vec<_>>().join(" ");
        let is_call = if x86 { m.starts_with("call") } else { matches!(m, "bl" | "blr") };
        let is_tail = if x86 { m.starts_with("jmp") } else { matches!(m, "b" | "br") };
        if conditional_branch(x86, m) {
            function.branches.push(format!("{m} {operand}"));
        } else if divide(x86, m) {
            function.forbidden.push(format!("{m} {operand}"));
        } else if is_call || is_tail {
            match target_symbol(&operand) {
                // A jump to a local label stays inside the function.
                Some(symbol) if is_tail && (symbol.starts_with(".L") || symbol.starts_with('L')) => {}
                Some(symbol) => function.callees.push(symbol),
                None => function.forbidden.push(format!("{m} {operand}")),
            }
        }
    }
    functions
}

/// Everything wrong with a function and with what it calls, as lines of text.
fn faults(name: &str, functions: &BTreeMap<String, Function>, depth: usize, out: &mut Vec<String>) {
    let Some(function) = functions.get(name) else {
        out.push(format!("calls out of the file: {name}"));
        return;
    };
    let looped = name.ends_with("_loop") || name.contains("divide") || name.contains("sqrt");
    if function.branches.len() > looped as usize {
        out.push(format!("{} conditional branches in {name}: {}", function.branches.len(), function.branches.join(", ")));
    }
    for forbidden in &function.forbidden {
        out.push(format!("{forbidden} in {name}"));
    }
    if depth > 8 {
        out.push(format!("call chain too deep at {name}"));
        return;
    }
    for callee in &function.callees {
        faults(callee, functions, depth + 1, out);
    }
}

fn main() {
    // The targets to check are the arguments, or all three with none given. The answer holds for the compiler that built the probes, so its version is printed with it.
    let named: Vec<String> = std::env::args().skip(1).collect();
    let targets: Vec<&str> = if named.is_empty() { TARGETS.to_vec() } else { named.iter().map(String::as_str).collect() };
    let version = Command::new("rustc").arg("--version").output().expect("rustc");
    print!("{}", String::from_utf8_lossy(&version.stdout));
    let mut failures = 0usize;
    let mut unchecked: Vec<&str> = Vec::new();
    for target in targets {
        let status = Command::new("cargo")
            .args(["rustc", "--release", "--lib", "--target", target, "--", "--emit", "asm"])
            .status()
            .expect("cargo");
        // A target that does not build here (not installed, most often) is reported and the rest are still checked.
        if !status.success() {
            println!("{target}\n  NOT CHECKED: the probes did not build (rustup target add {target})");
            unchecked.push(target);
            continue;
        }
        let directory = format!("target/{target}/release/deps");
        let path = std::fs::read_dir(&directory)
            .expect("deps")
            .map(|entry| entry.unwrap().path())
            .filter(|path| {
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                name.starts_with("ct_check-") && name.ends_with(".s")
            })
            .max_by_key(|path| path.metadata().unwrap().modified().unwrap())
            .expect("assembly output");
        let functions = parse(target.starts_with("x86_64"), &std::fs::read_to_string(&path).unwrap());

        println!("{target}");
        let mut probes = 0usize;
        for (name, function) in functions.iter().filter(|(name, _)| name.starts_with("ct_")) {
            let mut found = Vec::new();
            faults(name, &functions, 0, &mut found);
            println!(
                "  {} {name:24} {:4} instructions, {} conditional branch, {} call{}",
                if found.is_empty() { "pass" } else { "FAIL" },
                function.instructions,
                function.branches.len(),
                function.callees.len(),
                function.branches.iter().map(|b| format!("  [{b}]")).collect::<String>()
            );
            for fault in &found {
                println!("       {fault}");
            }
            failures += !found.is_empty() as usize;
            probes += 1;
        }
        assert!(probes > 0, "no probes found in {}", path.display());
        println!("  {probes} probes");
    }
    if failures > 0 {
        println!("{failures} probe(s) FAILED");
        std::process::exit(1);
    }
    if !unchecked.is_empty() {
        println!("probes pass where checked; NOT CHECKED: {}", unchecked.join(", "));
        std::process::exit(1);
    }
    println!("all probes pass");
}
