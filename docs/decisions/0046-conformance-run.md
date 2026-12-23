# 0046 • Conformance run over the whole corpus

Context: decision [0030](0030-tool-hierarchy-facts.md) gives the elaborated hierarchy of one corpus top as facts and extracts the same facts from pinned NVC 1.23.1 and GHDL 6.1.0. The conform gate asks that every corpus top agree with both tools where they report a fact, and that each disagreement be ruled on against the text. Two gaps stood in the way. NVC's own export gives generic values only for literal actuals, literal defaults and the top's overrides, so most generic facts were unknown on its side. And one top at a time, by hand, cannot cover 127 designs and 438 tops.

Alternatives:

- Read generic values through a foreign interface (VHPI or the tools' own APIs). Each tool has its own, and NVC's exposes less than its simulator knows; the reading would be tool code, not VHDL.
- Print the values from inside the design, with an edited copy of each entity. That modifies the design under test, which then no longer is the corpus.
- Extend `tool-facts` to loop over the corpus. Its output is a line-by-line comparison for a person; a corpus run needs counts per top and kind, a stable file to compare against, and parallel runs. The two share the extraction, not the report.

Decision:

- Wrapper. After the first elaboration gives the hierarchy, the tool elaborates a generated wrapper that instantiates the top with its default generics and with a signal for each port, keeping its defaults, and one probe entity per instance. A probe repeats the context clause of the instance's design unit, re-declares each generic as a constant of a subtype written with the generic's own subtype indication, reads it through an external constant name (8.7) of that subtype, and reports its image (16.2.2) in a concurrent assertion of severity note. A scalar view must match the object's bounds and direction, and a composite view without an index constraint takes the object's, so the generic's own subtype indication, in the order the generics are declared, is the view that matches. An array of characters has no TO_STRING (5.3.2.4, 5.7), so its elements are printed one by one, each by the image of its element type, and `?` when an image is no character literal. The run goes to time 0 only.
- What is probed. A probe is built for an instance whose header has constants only and that the tool shows with generics; a generic whose type is declared in an architecture cannot be named from the probe. A design that names its own root in an absolute pathname is not wrapped, as the wrapper moves the root.
- Failures. When the wrapper fails, it is elaborated with no probe; if that fails too, the wrapper outcome is failed with the reason. Otherwise the probes are bisected, at most 48 elaborations per top and tool, and each probe that fails alone is dropped and listed. The first-pass values are kept for the generics of dropped and skipped probes.
- Merging. A wrapper value that fills an unknown of the first pass is the tool's fact. One that differs from the first pass is listed as a mismatch, and the wrapper value is kept; the expected summary has none.
- Command. `cargo xtask conform [--jobs N] [--write] [DESIGN[:N] ...]` runs every top in parallel, by default on all available cores, with a time limit on each tool command (`TIMEOUT`, 120 s). For each top and tool it counts each fact kind in seven columns: agree, differ, downto only, tool only, unknown on the tool's side, unknown on downto's side, and pending in downto; a fact under a pending construct counts as pending. A tool that cannot elaborate a top is listed as failed. A run the corpus manifest exempts a tool from (`norun`) because the tool crashes on it is listed as exempt with its reason and not run, as those crashes come and go between runs and would make the summary differ by chance; runs exempt for a wrong simulation result, and `top` lines, are elaborated to time 0 as usual. The summary, `target/conform/summary.txt`, ends with the dropped and skipped probes and the mismatches; every fact that disagrees goes to `target/conform/disagreements.txt`, which is not checked in, as its 17,000 lines repeat a few causes and the counts per top and kind already change with any of them. A full run fails when the summary differs from `xtask/conform-expected.txt`; `--write` records it. The run is by hand under the pinned tools and is not in CI. Unit tests in `cargo test` check the wrapper and probe text, the report parser on recorded output of both tools, the bisection, the split of bindings and the tally.
- Extraction fixes it needed: NVC's VCD is read lossily, as it can hold bytes that are not text; NVC's dump keeps generics that are no constants as placeholders, so positions stay aligned; GHDL's names of unit copies (`dp_ramO1`) are mapped back to the unit as written; extended identifiers with spaces are split correctly in both fact readers.

Consequences:

Totals of the recorded summary (438 tops; GHDL runs 430 of them and NVC 415, the others being exempt in the corpus manifest):

| Tool | Kind | Agree | Differ | downto only | Tool only | Tool unknown | downto unknown | Pending |
|---|---|---|---|---|---|---|---|---|
| GHDL | scope | 11073 | 0 | 0 | 0 | 0 | 0 | 59 |
| GHDL | instance | 2070 | 0 | 0 | 0 | 0 | 0 | 24 |
| GHDL | alternative | 653 | 0 | 0 | 0 | 0 | 0 | 36 |
| GHDL | generic | 3897 | 0 | 0 | 0 | 102 | 6 | 23 |
| GHDL | port | 8657 | 0 | 0 | 0 | 0 | 0 | 161 |
| GHDL | signal | 5955 | 0 | 0 | 0 | 0 | 0 | 32 |
| GHDL | bounds | 14388 | 0 | 0 | 0 | 221 | 3 | 193 |
| NVC | scope | 9333 | 0 | 1633 | 1596 | 0 | 0 | 50 |
| NVC | instance | 1329 | 11 | 686 | 686 | 9 | 0 | 14 |
| NVC | alternative | 315 | 0 | 316 | 4 | 0 | 0 | 36 |
| NVC | generic | 2450 | 8 | 1162 | 1168 | 269 | 0 | 14 |
| NVC | port | 6464 | 0 | 2028 | 2040 | 0 | 0 | 98 |
| NVC | signal | 5499 | 0 | 397 | 398 | 0 | 0 | 14 |
| NVC | bounds | 11111 | 25 | 2425 | 2438 | 779 | 48 | 112 |

- No fact of downto disagrees with GHDL. Every disagreement with NVC was ruled against the text and is NVC's; most are one deviation counted many times, as a generate block named by its alternative moves every fact beneath it. They are, by cause:
  - if and case generate blocks named by the alternative label instead of the generate statement label (14.5.3, 16.2.5; #85): bitonic_sorter, tree_adder, fft_twiddle, generate_nest, axis_width_conv, scrambler_bank, xbar_cfgs, generate_zoo;
  - for generate indices of an enumeration type given as positions (16.2.5; #85): goertzel, arbiter, generate_zoo, soc_config;
  - bounds with an enumeration index given as positions, a limit of the VCD export: arbiter, generate_zoo, lexical_zoo, power_meter, soc_config, microcode_seq, packet_classifier;
  - generate configurations applied per index or to the wrong alternative (3.4.2; #85): config_zoo, xbar_cfgs, bus_matrix_guarded;
  - a default binding to an entity of another library, which 7.3.3 leaves unbound and NVC binds: axil_interconnect;
  - the image of an extended identifier enumeration literal in lower case (16.2.2, 15.4.3; #85): bus_matrix_guarded.
- Tops a tool cannot elaborate: GHDL 15, each a crash of its RTI dump (gray_counter, filter_bank, adc_logger, crc_link, fft_twiddle; #86); NVC 1, power_meter top 3, where NVC stops on a conversion of a real out of the range of INTEGER as 9.3.6 asks and GHDL does not (#86). NVC is exempt, by the corpus manifest, from 4 runs that crash in a resolution function (guarded_blocks tops 1 and 2, resolved_bus tops 1 and 2; #85); that crash came and went between full runs.
- Probes dropped: GHDL crashes on an external name into an architecture with a use clause in its declarative part, and on a pathname through a case generate (8.7; #86); NVC does not find a pathname through an if or case generate by the statement label (8.7; #85). Designs that name their root in an absolute pathname are not wrapped (external_names_tb, probe_harness, timing_groups, trace_recorder, power_seq, framer_default, credit_probe, perf_counters).
- Unknown on downto's side where a tool knows the fact: the bounds of types of package instances whose actuals read an enclosing generic (#180), and a deferred constant whose value is in the package body (#181). The GHDL generic values of integral reals of a user floating type print without a point and stay unknown on downto's side by the rule of 0030.
- Cost: a full run takes 98 s of wall time with 15 jobs, with a maximum resident set of 249 MB as `/usr/bin/time -l` reports it; per top, NVC averages 0.7 s (at most 6.3 s) and GHDL 2.6 s (at most 11.9 s), both runs and the wrapper included. downto's own elaboration of every corpus top, `xtask bench-child corpus elab`, takes 39.7 billion instructions, 2.4 to 3.2 s and 93 to 100 MB peak resident memory.
- The wrapper depends on both tools reading external names correctly; where a tool cannot, the probe is dropped and the first-pass value stands, so a tool defect never becomes a downto disagreement. Values of composite generics other than strings and arrays of characters stay unknown, as in 0030.
