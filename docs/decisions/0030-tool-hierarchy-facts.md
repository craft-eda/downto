# 0030 • Hierarchy facts from the reference tools

Context: the conform stage compares downto's elaborated design with pinned NVC 1.23.1 and GHDL 6.1.0 (DT-06). It compares the instance hierarchy, the design entity bound at each instance, generic values, port and signal types and bounds, the expansion of generate statements, and block and process labels. Neither tool has a documented, stable export of its elaborated design. What each one can give was established by experiment on the corpus and on small probe designs, without modifying any design source. Every route below was tried with the pinned tools unless the table says otherwise.

NVC 1.23.1:

| Route | Command | Gives | Limits |
|---|---|---|---|
| Coverage database | `nvc -e --cover=statement TOP -r`, then `nvc --cover-export --format=xml -o OUT FILE.ncdb` | Every block of the hierarchy as a nested scope with its instance name, its `block_name` (the generate statement label, or `ENTITY-ARCH` for an instance) and source location | No generics, ports or types. The help text calls the XML format liable to change |
| Elaborated dump | `nvc --dump --elab TOP` (not in `--help`; reads the saved elaboration) | Each block as VHDL text: generic and port declarations with modes and subtypes, generic and port maps, signals, processes, the `-- Instance` comment of an instance | Generic actuals of inner instances are source expressions, not values. Types are as written, unevaluated. The option is undocumented |
| Waveform | `-r --stop-time=0fs --format=vcd --wave=OUT --dump-arrays` | Scopes and every signal of a logic or array type, with index ranges in `[l:r]` per level and record scopes | No direction when both bounds are equal. Indices of an enumeration index type are positions. Integer and enumeration signals carry no range. A collapsed port has the actual's size in `$var` |
| Statistics | `-e --stats` | Instance count per `WORK.ENTITY-ARCH` | Counts only |
| GTKWave save file | `--gtkw` | Signal list | Nothing the VCD lacks |
| VHPI | `-r --load=PLUGIN` | Through a Rust plugin: the whole hierarchy, the design unit `WORK.ENTITY-ARCH` per instance, generic values, port and signal ranges, constants | Needs `unsafe` FFI, which the workspace forbids; tried in a scratch crate only |
| `'PATH_NAME`, `'INSTANCE_NAME` | probe statements in a wrapper | Paths as the language defines them | Needs a generated wrapper or edited sources; tried on probe designs only |

GHDL 6.1.0 (mcode):

| Route | Command | Gives | Limits |
|---|---|---|---|
| RTI dump | `ghdl --elab-run TOP --dump-rti --stop-time=0fs` | Every block, instance, component, for generate index, if or case generate alternative label (or `B<n>` for an unlabelled one), process, generic value, port, signal and the declarations of its types, with bounds | A resolved subtype shows its base type (`unresolved_unsigned`); a port of an unconstrained type has no bounds; no port modes; no library names. Prints nothing with `--no-run` |
| Tree display | `--disp-tree=inst`, `=proc` or `=port` with the same run | Entity and architecture per instance, processes, ports with modes | No generics or bounds |
| Waveforms | `--vcd=`, `--fst=`, `--wave=` (GHW, read with `ghwdump -h -t`) | Scopes and signals with types (GHW) | Case generate scopes are missing from GHW and VCD, and VCD drops arrays of arrays. `--vcd` together with `--fst` aborts (see defects) |
| VHPI | `--vhpi=PLUGIN` | Nothing usable | `vhpi_register_cb` and `vhpi_handle` report not implemented |
| VPI | `--vpi=PLUGIN` | Not tried | The library names VPI parameter and module objects |

Tool defects found, each with a probe design outside the repository:

- NVC applies a block configuration whose generate specification names one value or a range of a for generate to every block that the generate statement produces. LRM 3.4.2 restricts it to the blocks for the values specified. In config_zoo `checksum_fast`, NVC binds all four stages to `adder(lookahead)`; GHDL binds them as configured, and NVC's `--stats` confirms the count.
- NVC names the block of an if or case generate statement after the alternative label in `'PATH_NAME`, `'INSTANCE_NAME`, VCD scopes, coverage and its dump. When the condition is static, the generate statement label is lost entirely. LRM 14.5.3 gives the block the label of the generate statement, and LRM 16.2.5 builds paths from that label.
- NVC writes the index of a for generate statement over an enumeration type as a position number, `g(0)`. LRM 16.2.5 requires a literal that denotes the value of the generate parameter.
- NVC omits unbound component instances from every export. It also omits the instances inside an if generate alternative that a configuration binds in soc_config, which is already exempted in the corpus manifest.
- GHDL aborts with an internal error (`path_add_element: cannot handle IIR_KIND_CASE_GENERATE_STATEMENT`) on `'PATH_NAME` of an object inside a case generate alternative.
- GHDL aborts with an assertion failure when given `--vcd` and `--fst` together.

Alternatives:

- Use NVC VHPI through a Rust plugin. It gives the most complete NVC facts but needs `unsafe` code, an exception to the workspace's `forbid`.
- Generate wrapper probes, a top that reports `'PATH_NAME`, `'INSTANCE_NAME` and attributes of each object. This needs elaborated knowledge of the design to place them and cannot read inside instances without editing sources.
- Use waveforms alone. These lose ports of scalar types and case generate blocks, and lose directions.
- Use GHDL's RTI alone. This is a single reference, and the RTI has GHDL's own errors.
- Combine documented and undocumented text outputs of both tools, normalise them to one form, and mark what a tool does not give as unknown.

Decision: `cargo xtask tool-facts DESIGN [N]` takes the Nth top of a corpus design and does three things:

- It extracts facts with NVC from the coverage XML (hierarchy, bindings, generate labels), `--dump --elab` (port modes, generic names, literal generic values) and the VCD (bounds).
- It extracts facts with GHDL from `--dump-rti` (hierarchy, bindings, generics, bounds, alternatives) and `--disp-tree=port` (port modes).
- It normalises both, compares them and writes the raw outputs and both fact sets to `target/tool-facts/`.

The fact set compared is the following:

- `scope PATH`: one line per block.
- `instance PATH ENTITY(ARCH)`, or `unbound` for an unbound component instance.
- `alternative PATH LABEL`: the alternative label taken by an if or case generate statement.
- `generic PATH NAME VALUE`.
- `port PATH NAME MODE`.
- `signal PATH NAME`.
- `bounds PATH NAME BOUNDS`.

Paths use the generate statement label and the value of the generate parameter, as LRM 14.5.3 and 16.2.5 build them, so the tool defects above show up as one-sided facts instead of being normalised away. A field a tool does not give is `?`, which the comparison counts apart from agreement and difference. Processes, drivers, library names and the values of composite, physical, real and bit string generics are not compared yet. The comparison reports and never votes: a difference goes to standards review, as DT-06 requires.

The pinned tools on the corpus give these results. For each design and top, the first two columns give the number of facts with the unknown ones in parentheses, and the other columns give the comparison:

| Design top | NVC | GHDL | same | unknown | differ | NVC only | GHDL only | Cause of the differences |
|---|---|---|---|---|---|---|---|---|
| fifo_sync 3 | 46 (0) | 46 (0) | 46 | 0 | 0 | 0 | 0 | |
| crc_gen 1 | 144 (5) | 144 (0) | 139 | 5 | 0 | 0 | 0 | |
| backplane_arb 3 | 172 (3) | 172 (0) | 169 | 3 | 0 | 0 | 0 | |
| generate_zoo 3 | 48 (4) | 48 (0) | 44 | 4 | 0 | 0 | 0 | |
| config_zoo 2 | 224 (37) | 224 (1) | 186 | 38 | 0 | 0 | 0 | |
| config_zoo 4 | 176 (16) | 176 (1) | 159 | 17 | 0 | 0 | 0 | |
| generate_zoo 1 | 279 (15) | 282 (0) | 136 | 12 | 1 | 130 | 133 | Enumeration for generate as positions |
| generate_zoo 2 | 319 (24) | 322 (0) | 208 | 21 | 1 | 89 | 92 | Same as generate_zoo 1 |
| generate_zoo 4 | 24 (6) | 26 (0) | 12 | 5 | 0 | 7 | 9 | Static if generate named by the alternative |
| scrambler_bank 4 | 176 (16) | 184 (0) | 152 | 16 | 0 | 8 | 16 | Alternative label in the path |
| tree_adder 4 | 189 (15) | 204 (0) | 33 | 1 | 0 | 155 | 170 | Alternative label in the path of a recursive design |
| xbar_cfgs 3 | 284 (19) | 290 (4) | 181 | 15 | 0 | 88 | 94 | Alternative label in the path |
| xbar_cfgs 4 | 212 (19) | 228 (0) | 186 | 19 | 3 | 4 | 20 | Per-index generate configuration |
| config_zoo 1 | 361 (52) | 383 (2) | 284 | 46 | 3 | 28 | 50 | Per-index generate configuration |
| config_zoo 3 | 176 (25) | 206 (1) | 127 | 18 | 3 | 28 | 58 | Per-index generate configuration |
| soc_config 2 | 250 (4) | 315 (3) | 245 | 1 | 1 | 3 | 68 | Configured instances in if generate alternatives, enumeration for generate, unbound instance |
| soc_config 4 | 89 (1) | 110 (1) | 89 | 0 | 0 | 0 | 21 | Configured instances in if generate alternatives |
| mac_cluster 3 | – | 19 (0) | | | | | | GHDL only in the manifest |

The remaining unknowns are mostly NVC generic values that are expressions in its dump. An array signal whose index type is an enumeration type differs in its bounds, because NVC gives positions. Each run takes 0.7 to 1.7 s.

Consequences:

- The conform stage can compare hierarchy, bindings, generate expansion, port modes, signals and array bounds against both tools today. It can compare generic values in full against GHDL only, and against NVC for literal values and the top's overrides.
- downto's elaboration dump should print the same fact form, so that a comparison is a diff of sorted lines.
- The NVC routes rely on an undocumented option and an XML schema the tool reserves the right to change. Moving the pin may break the extractor, which its unit tests on recorded output will show.
- GHDL's RTI dump is the more complete source, but its own errors (base types of resolved subtypes, unbounded ports of unconstrained types) mean that agreement with GHDL alone is not conformance.
- Running to time 0 executes the initial cycle of every process. A failed assertion at time 0 does not stop extraction: NVC's run status is not checked once its coverage database exists, and GHDL runs with `--assert-level=none`. Any other run failure of GHDL, and a design that hangs at time 0 in either tool, stops extraction at the wall-clock limit or with an error.
- Generic values of composite, physical, real and bit string types are `?` from both tools. Scalar ranges of integer and enumeration signals, and the difference between a two-dimensional array and an array of arrays in VCD, are not compared.
- An unlabelled GHDL alternative named `B<n>` cannot be told from a user label of that spelling.
- The following need an owner decision:
  - Allowing `unsafe` code for an NVC VHPI plugin crate, which would give complete NVC generic values and ranges.
  - Generating wrapper probes that report `'PATH_NAME` and attribute values, which avoids FFI but sees only what the top can name.
  - Accepting NVC generic values as unknown.
- Not tried: reading NVC's FST output, GHDL's VPI, and the type attributes NVC writes into VCD as `$attrbegin` records.
- The tool defects above are recorded for the tool shortcoming reports and for standards review.

This record extends 0019 and supersedes no decision.
