#!/usr/bin/env python3
# ================================================================
#  Prints "<agents> <busy>" for agent-mode.sh (intelligent mode):
#    agents  coding agents running on this computer (claude, opencode,
#            pi, codex - from a terminal, tuios or T3 Code alike)
#    busy    how many of them (with their child processes: builds,
#            tests, ...) used CPU during a 2 second window
#  Waiting for the model with no CPU use looks idle; the grace time of
#  agent-mode.sh covers those gaps.
# ================================================================
import os
import time

NAMES = {"claude", "opencode", "pi", "codex"}
INTERPRETERS = {"node", "bun", "deno"}   # pi runs as "node .../pi"
WINDOW = 2.0
MIN_TICKS = 3                            # ~1.5% of one core over the window


def snapshot():
    procs = {}
    for d in os.listdir("/proc"):
        if not d.isdigit():
            continue
        try:
            with open(f"/proc/{d}/stat") as f:
                rest = f.read().rsplit(")", 1)[1].split()
            with open(f"/proc/{d}/cmdline", "rb") as f:
                argv = f.read().split(b"\0")
        except (OSError, IndexError):
            continue  # process ended while reading
        procs[int(d)] = (int(rest[1]), int(rest[11]) + int(rest[12]), argv)
    return procs


def is_agent(argv):
    name = os.path.basename(argv[0].decode(errors="replace"))
    if name in INTERPRETERS and len(argv) > 1:
        name = os.path.basename(argv[1].decode(errors="replace"))
    return name in NAMES


def main():
    before = snapshot()
    time.sleep(WINDOW)
    after = snapshot()

    roots = [p for p, (_, _, argv) in after.items() if argv and is_agent(argv)]
    children = {}
    for p, (ppid, _, _) in after.items():
        children.setdefault(ppid, []).append(p)

    busy = 0
    for root in roots:
        ticks, stack = 0, [root]
        while stack:
            p = stack.pop()
            stack.extend(children.get(p, []))
            now = after[p][1]
            ticks += now - before[p][1] if p in before else now  # new process: all of it is new work
        busy += ticks >= MIN_TICKS
    print(len(roots), busy)


if __name__ == "__main__":
    main()
