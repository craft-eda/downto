"""Fill `seeded` and `expect` lines of a reject manifest from tool logs.

    LOGS=/tmp/logs tools/reject.sh [case ...]        # inside the pinned nix shell
    python3 tools/reject_record.py MANIFEST /tmp/logs [case ...]

For each case with logs, `seeded` becomes the current text of the defect line
and each rejecting tool gets an `expect` line: its first error message as an
extended regular expression, with paths removed. Existing lines are replaced.
Defect paths are relative to REJECT_DIR (default: the repository's corpus).
Review every recorded message: it must state the case's defect.
"""
import os
import pathlib
import re
import sys

NVC = re.compile(r"^\*\* (?:Error|Fatal|Failure): (.*)$")
GHDL = [
    re.compile(r":\d+:\d+:\s*error:\s*(.*)$"),
    re.compile(r":\d+:\d+:\s*(\((?:assert|report) failure\).*)$"),
    re.compile(r"^ghdl:error:\s*(.*)$"),
    re.compile(r"^[^ ]*:error:\s*(.*)$"),
]
SPECIAL = set(".[](){}*+?|^$\\")


def first_message(tool, log):
    for line in log.splitlines():
        if tool == "nvc":
            m = NVC.match(line.strip())
            if m:
                return m.group(1)
        else:
            if ":warning:" in line:
                continue
            for pattern in GHDL:
                m = pattern.search(line)
                if m:
                    return m.group(1)
    return None


def to_regex(message):
    message = re.sub(r"/[^\s\"']+", "\0", message.strip())[:100]
    out = []
    for ch in message:
        if ch == "\0":
            out.append(".*")
        elif ch in SPECIAL:
            out.append("\\" + ch)
        else:
            out.append(ch)
    return "".join(out).strip()


def main():
    manifest = pathlib.Path(sys.argv[1])
    logs = pathlib.Path(sys.argv[2])
    only = set(sys.argv[3:])
    root = pathlib.Path(__file__).resolve().parent.parent
    base = pathlib.Path(os.environ.get("REJECT_DIR", root / "crates/downto/tests/reject"))
    blocks, block = [], []
    for line in manifest.read_text().splitlines():
        if line.startswith("case ") and block:
            blocks.append(block)
            block = []
        block.append(line)
    blocks.append(block)
    out = []
    for block in blocks:
        name = block[0].split()[1] if block[0].startswith("case ") else None
        if name is None or (only and name not in only):
            out.extend(block)
            continue
        defect = next((l.split() for l in block if l.startswith("defect ")), None)
        verdicts = {l.split()[1]: l.split()[0] for l in block if l.split()[:1] in (["reject"], ["accept"])}
        kept = [l for l in block if not l.startswith(("seeded", "expect "))]
        while kept and kept[-1] == "":
            kept.pop()
        new = []
        for line in kept:
            new.append(line)
            if line.startswith("defect ") and defect:
                text = (base / defect[1]).read_text().splitlines()[int(defect[2]) - 1]
                new.append(f"seeded {text}")
        for tool in ("nvc", "ghdl"):
            if verdicts.get(tool) != "reject":
                continue
            path = logs / f"{name}.{tool}.log"
            message = first_message(tool, path.read_text(errors="replace")) if path.exists() else None
            if message:
                new.append(f"expect {tool} {to_regex(message)}")
            else:
                print(f"{name}: no {tool} message recorded", file=sys.stderr)
        new.append("")
        out.extend(new)
    manifest.write_text("\n".join(out).rstrip("\n") + "\n")


if __name__ == "__main__":
    main()
