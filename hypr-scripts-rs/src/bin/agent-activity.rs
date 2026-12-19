//! Prints "<agents> <busy>" for agent-mode.sh (port of agent-activity.py)
use std::collections::HashMap;
use std::{fs, thread, time::Duration};

const NAMES: [&str; 4] = ["claude", "opencode", "pi", "codex"];
const INTERPRETERS: [&str; 3] = ["node", "bun", "deno"]; // pi runs as "node .../pi"
const MIN_TICKS: u64 = 3; // ~1.5% of one core over the 2 s window

struct Proc {
    ppid: u32,
    ticks: u64,
    argv: Vec<Vec<u8>>,
}

fn snapshot() -> HashMap<u32, Proc> {
    let mut procs = HashMap::new();
    for e in fs::read_dir("/proc").into_iter().flatten().flatten() {
        let Some(pid) = e.file_name().to_str().and_then(|s| s.parse::<u32>().ok()) else { continue };
        let (Ok(stat), Ok(cmd)) = (fs::read(format!("/proc/{pid}/stat")), fs::read(format!("/proc/{pid}/cmdline")))
        else { continue }; // process ended while reading
        let Some(close) = stat.iter().rposition(|&b| b == b')') else { continue };
        let rest: Vec<&[u8]> = stat[close + 1..].split(|b| b.is_ascii_whitespace()).filter(|s| !s.is_empty()).collect();
        let num = |i: usize| rest.get(i).and_then(|s| std::str::from_utf8(s).ok()?.parse::<u64>().ok());
        let (Some(ppid), Some(ut), Some(st)) = (num(1), num(11), num(12)) else { continue };
        let argv = cmd.split(|&b| b == 0).map(<[u8]>::to_vec).collect();
        procs.insert(pid, Proc { ppid: ppid as u32, ticks: ut + st, argv });
    }
    procs
}

fn base(arg: &[u8]) -> String {
    let s = String::from_utf8_lossy(arg);
    s.rsplit('/').next().unwrap_or("").to_string()
}

fn is_agent(argv: &[Vec<u8>]) -> bool {
    let mut name = base(&argv[0]);
    if INTERPRETERS.contains(&name.as_str()) && argv.len() > 1 {
        name = base(&argv[1]);
    }
    NAMES.contains(&name.as_str())
}

fn main() {
    let before = snapshot();
    thread::sleep(Duration::from_secs(2));
    let after = snapshot();

    let roots: Vec<u32> = after.iter().filter(|(_, p)| !p.argv.is_empty() && is_agent(&p.argv)).map(|(&k, _)| k).collect();
    let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
    for (&pid, p) in &after {
        children.entry(p.ppid).or_default().push(pid);
    }

    let mut busy = 0;
    for &root in &roots {
        let (mut ticks, mut stack) = (0u64, vec![root]);
        while let Some(p) = stack.pop() {
            stack.extend(children.get(&p).into_iter().flatten());
            let now = after[&p].ticks;
            ticks += match before.get(&p) {
                Some(b) => now.saturating_sub(b.ticks),
                None => now, // new process: all of it is new work
            };
        }
        busy += (ticks >= MIN_TICKS) as u32;
    }
    println!("{} {}", roots.len(), busy);
}
