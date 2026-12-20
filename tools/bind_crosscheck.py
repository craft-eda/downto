"""Cross-check `downto bind` fixtures against NVC and GHDL. Not run in CI.

For every fixture in crates/downto/tests/lit/bind, analyse its `-- FILE:`
sections with the reference tools in order and compare acceptance with the
fixture: a fixture whose RUN line starts with `not` expects an error. Prints
one line per fixture where a tool disagrees, then totals.

    python3 tools/bind_crosscheck.py [FIXTURE...]

Needs Nix; the tools come from a pinned nixpkgs revision.
"""
import pathlib
import re
import subprocess
import sys
import tempfile

NIXPKGS = "github:NixOS/nixpkgs/f13cc2263db2091fb4650f8029eb334455cbde33"
TOOLS = ("nvc", "ghdl")
LIBRARY = re.compile(r"^(\w+)=(.+)$")


def sections(text):
    """The fixture's files, in order, and its RUN line."""
    run = next(l for l in text.splitlines() if l.startswith("-- RUN:"))
    parts = re.split(r"^-- FILE: (\S+)\n", text, flags=re.M)
    files = list(zip(parts[1::2], parts[2::2]))
    return run, files


def analyse(tool, run, files, directory):
    """Analyse the files in the order and libraries of the RUN line."""
    args = run.split("bind", 1)[1].split("|")[0].split()
    order = []
    skip = False
    for arg in args:
        if skip:
            skip = False
            continue
        if arg in ("--unit", "--std"):
            skip = True
            continue
        if arg.startswith("-") or arg.startswith("2>"):
            continue
        m = LIBRARY.match(arg)
        library, name = (m.group(1), m.group(2)) if m else ("work", arg)
        order.append((library, name))
    for name, text in files:
        (directory / name).write_text(text)
    ok = True
    for library, name in order:
        if tool == "nvc":
            cmd = ["nvc", "--std=2008", f"--work={library}", "-a", name]
        else:
            cmd = ["ghdl", "-a", "--std=08", f"--work={library}", name]
        result = subprocess.run(
            ["nix", "shell", f"{NIXPKGS}#{tool}", "-c", *cmd],
            cwd=directory,
            capture_output=True,
            text=True,
        )
        ok = ok and result.returncode == 0
    return ok


def main():
    root = pathlib.Path(__file__).resolve().parent.parent
    paths = [pathlib.Path(p) for p in sys.argv[1:]] or sorted(
        (root / "crates/downto/tests/lit/bind").glob("*.vhd")
    )
    disagreements = {tool: 0 for tool in TOOLS}
    for path in paths:
        run, files = sections(path.read_text())
        expect_ok = not run.split(":", 1)[1].strip().startswith("not")
        for tool in TOOLS:
            with tempfile.TemporaryDirectory() as d:
                ok = analyse(tool, run, files, pathlib.Path(d))
            if ok != expect_ok:
                disagreements[tool] += 1
                verdict = "accepts" if ok else "rejects"
                print(f"{path.name}: {tool} {verdict}, downto {'accepts' if expect_ok else 'rejects'}")
    print(f"{len(paths)} fixtures; disagreements: {disagreements}")


if __name__ == "__main__":
    main()
