# 0018 • Apache-2.0 licence

Context: the founding specification proposed MIT OR Apache-2.0 for original code and left the choice to the owner. The repository vendors the IEEE packages, which are Apache-2.0, and writes its own STD packages.

Alternatives: MIT OR Apache-2.0, the common Rust dual licence, which lets a user take the work without the patent grant; MIT alone, which has no patent grant and would differ from the vendored sources; a copyleft licence, which would restrict embedding the library in tools.

Decision: the owner licenses the project under the Apache License 2.0 alone. `LICENSE` at the repository root holds the unmodified licence text, and every crate manifest declares `license = "Apache-2.0"`.

Consequences: original code and the vendored IEEE packages share one licence, and every user receives the patent grant. The vendored IEEE directory keeps its own LICENSE and NOTICE; a root NOTICE is not needed while third-party notices live there. Dependencies must have licences compatible with distribution under Apache-2.0. No previous decision is superseded.
