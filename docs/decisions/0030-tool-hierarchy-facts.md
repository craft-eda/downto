# 0030 • Hierarchy facts from the reference tools

Context: the conform stage compares downto's elaborated design with pinned NVC 1.23.1 and GHDL 6.1.0 (DT-06). It compares the instance hierarchy, the design entity bound at each instance, generic values, port and signal types and bounds, the expansion of generate statements, and block and process labels. Neither tool has a documented, stable export of its elaborated design. What each one can give was established by experiment on the corpus and on small probe designs, without modifying any design source. Every route below was tried with the pinned tools unless the table says otherwise.

NVC 1.23.1:

| Route | Command | Gives | Limits |
|---|---|---|---|
| Coverage database | `nvc -e --cover=statement TOP -r`, then `nvc --cover-export --format=xml -o OUT FILE.ncdb` | Every block of the hierarchy as a nested scope with its instance name, its `block_name` (the generate statement label, or `ENTITY-ARCH` for an instance) and source location | No generics, ports or types. `--help` lists only `cobertura` for `--format`; the manual page documents `xml` and says its schema may change between releases |
| Elaborated dump | `nvc --dump --elab TOP` (in neither `--help` nor the manual page; reads the saved elaboration) | Each block as VHDL text: generic declarations with defaults, port declarations with modes and subtypes, generic and port maps, signals, processes, the `-- Instance` comment of an instance | Generic actuals of inner instances are source expressions, not values. Reals are printed with six decimal places, so they are rounded. Types are as written, unevaluated |
| Waveform | `-r --stop-time=0fs --format=vcd --wave=OUT --dump-arrays` | Scopes and every signal of a logic, string or array type, with index ranges in `[l:r]` per level, and record scopes | No direction when both bounds are equal. A `string` variable always has size 0, so only the length of its value tells its direction. Indices of an enumeration index type are positions. Integer and enumeration signals carry no range. A collapsed port has the actual's size in `$var`. An element of an array of records is a scope of its own (`pa[0]`) |
| Statistics | `-e --stats` | Instance count per `WORK.ENTITY-ARCH` | Counts only |
| GTKWave save file | `--gtkw` | Signal list | Nothing the VCD lacks |
| VHPI | `-r --load=PLUGIN` | Through a Rust plugin: the whole hierarchy, the design unit `WORK.ENTITY-ARCH` per instance, generic values, port and signal ranges, constants | Needs `unsafe` FFI, which the workspace forbids; tried in a scratch crate only |
| External names in a wrapper | a generated top that instantiates TOP and reads `<<constant .wrap.top.g(2).u.w : integer>>` (LRM 8.7) | The value of any generic, constant, port or signal whose subtype the wrapper can name, at any depth | Needs the hierarchy first, from the coverage database. Tried on probe designs: generics of integer and real type, a port and a signal of unconstrained array subtype, all read correctly |

GHDL 6.1.0 (mcode):

| Route | Command | Gives | Limits |
|---|---|---|---|
| RTI dump | `ghdl --elab-run TOP --dump-rti --stop-time=0fs` | Every block, instance, component, for generate index, if or case generate alternative label (or `B<n>` for an unlabelled one), process, generic value, port, signal and the declarations of its types, with bounds | Export limits: a resolved subtype shows its base type (`unresolved_unsigned`); a port of an unconstrained type has no bounds, although the simulation gives it the right ones; reals are printed with six significant digits; no port modes; no library names. Prints nothing with `--no-run` |
| Tree display | `--disp-tree=inst`, `=proc` or `=port` with the same run | Entity and architecture per instance, processes, ports with modes | No generics or bounds |
| Waveforms | `--vcd=`, `--fst=`, `--wave=` (GHW, read with `ghwdump -h -t`) | Scopes and signals with types (GHW) | Case generate scopes are missing from GHW and VCD, and VCD drops arrays of arrays. `--fst` together with `--wave` aborts (see below) |
| VHPI | `--vhpi=PLUGIN` | Nothing usable | `vhpi_register_cb` and `vhpi_handle` report not implemented |
| VPI | `--vpi=PLUGIN` | Not tried | The library names VPI parameter and module objects |
| External names in a wrapper | as for NVC | As for NVC | Tried on the same probe designs, with the same results |

Tool defects found, each with a probe design outside the repository:

- NVC applies a block configuration whose generate specification names one value or a range of a for generate to every block that the generate statement produces. LRM 3.4.2 restricts it to the blocks for the values specified. With `for g(1)` bound to `leaf(a)` and `for g(2 to 3)` to `leaf(b)`, NVC binds all three blocks to `a`. In config_zoo `checksum_fast` it binds all four stages to `adder(lookahead)`. GHDL binds both as configured, and NVC's `--stats` confirms its counts.
- NVC resolves a block configuration that names an alternative of an if generate (`for ig(alt2)`) against the first alternative. LRM 3.4.2 applies such a configuration only to the block generated for the named alternative, and only when that alternative is the one generated. The probe declares `u` in both `alt1` and `alt2`, configures `for ig(alt2) for u : leaf_c use entity work.leaf(b)`, and selects the alternative with generic `N`:
  - With `alt2` generated (`N = 2`), NVC leaves `u` unbound and warns that it cannot find an entity for the component. GHDL binds it to `leaf(b)`.
  - With `alt1` generated (`N = 1`), NVC binds `alt1`'s `u` to `leaf(b)`, applying the configuration to the wrong block. GHDL correctly leaves it unbound.
  - A component configuration for an instance that only a later alternative declares is rejected at analysis ("instance V not found").
  - When the first condition is locally static and false (`ig : if alt1: false generate elsif alt2: true generate u : leaf_c; end generate;`), `for ig(alt2)` is rejected at analysis ("no visible declaration for IG").
  - A configuration with `for all` binds nothing. In soc_config this leaves the timers of the `elsif` alternative `g_timer` unbound, which the corpus manifest already exempts from simulation.
- NVC's `--dump --elab` prints a negative physical value without its unit (`-1000000` for a TIME of `-1 ns`), while it prints a positive one with it (`2000000000 FS`). Both tools print a doubled quotation mark undoubled: NVC's dump prints `"a" b"` for `"a"" b"`, and GHDL's RTI dump prints the same. NVC's dump and VCD also print a doubled backslash in an extended identifier undoubled, `\a\b\` for `\a\\b\`, which GHDL keeps. So a signal named `\a\\b\` gives one-sided facts. In a generic map such as `("a" b", 3)` the printed text can be split in more than one way. The VCD writes every name in lower case, extended identifiers included, so `\Sig\` and `\sig\` share one name.
- NVC 1.23.1 with `--format=vcd --wave=FILE` stops with "fstReaderOpen failed for temporary FST file" and exit status 1 on a design that has no signals, such as `entity t is end entity; architecture a of t is begin end architecture;`. It writes VCD by converting a temporary FST file. Without `--wave` the same run succeeds. `tool-facts` therefore fails for such a top.
- NVC names the block of an if or case generate statement after the alternative label in `'PATH_NAME`, `'INSTANCE_NAME`, VCD scopes, coverage and its dump. LRM 14.5.3 gives the block the label of the generate statement, and LRM 16.2.5 builds paths from that label. Usually the coverage database still gives the generate statement label as `block_name` (`LOG_IMPL` with `IMPL` in lane_array). The extractor uses it, so those paths agree with GHDL and only the `alternative` fact records the label. In other blocks NVC loses the generate statement label entirely, and `block_name` is the alternative label too. This happens at the root of generate_zoo top 4, whose generics are set on the command line, in instances inside scrambler_bank, tree_adder, xbar_cfgs and axis_width_conv, and in a probe whose condition is static. Those blocks' facts are one-sided. What decides between the two cases is not pinned down.
- NVC drops the block of a case generate statement whose chosen alternative has declarations and no concurrent statements: no scope appears in the VCD, the dump or the coverage database. LRM 14.5.3 generates one block for the chosen alternative. An if generate in the same situation is kept.
- NVC writes the index of a for generate statement over an enumeration type as a position number, `g(0)`. LRM 16.2.5 requires a literal that denotes the value of the generate parameter.
- GHDL aborts with an internal error (`path_add_element: cannot handle IIR_KIND_CASE_GENERATE_STATEMENT`) on `'PATH_NAME` of an object inside a case generate alternative.
- GHDL aborts with `ADA.ASSERTIONS.ASSERTION_ERROR : simul-fst.adb:751` when given `--fst` and `--wave` together, in either order, even for `signal s : bit; ... s <= not s after 1 ns;` run with `ghdl --elab-run --std=08 t --fst=t.fst --wave=t.ghw --stop-time=5ns`. `--vcd` with `--fst`, and `--vcd` with `--wave`, work.

An unbound component instance is not a defect of either tool. Elaborating a component instantiation statement whose instance is not bound has no effect and creates no block (LRM 14.5.4), and the notes of LRM 8.7 likewise allow its declarative region not to exist. NVC omits such an instance from its coverage database. GHDL keeps an empty instance holding the component's ports, which is its own representation.

Alternatives:

- Use NVC VHPI through a Rust plugin. It gives NVC generic values and ranges, but needs `unsafe` code, an exception to the workspace's `forbid`. It only ever serves NVC, because GHDL's VHPI is not usable, and it depends on how complete NVC's VHPI is.
- Generate a wrapper that names each generic through an external name (LRM 8.7) and reports its value. It uses only language semantics that both tools implement. It reaches every instance at any depth without editing sources, and costs a second elaboration per top. The wrapper must name each object's subtype: for a scalar, an external name whose subtype differs in bounds or direction from the object's is an error (LRM 8.7). A generic whose type is declared in an architecture cannot be named from outside. Both tools read external constants and signals correctly, also of unconstrained subtype. NVC fails in only one case: `'PATH_NAME` of an alias of an external signal name, of any subtype, stops it at initialisation with "cannot get hierachical name". GHDL gives the alias's own path (`:wrap::s1`), as a note of LRM 16.2.5 gives for an alias. The wrapper reads values, not path names, so this does not affect it.
- Accept NVC generic values as unknown where its dump gives no literal.
- Use waveforms alone. These lose ports of scalar types and case generate blocks, and lose directions.
- Use GHDL's RTI alone. This is a single reference, with GHDL's own export limits.
- Combine documented and undocumented text outputs of both tools, normalise them to one form, and mark what a tool does not give as unknown.

Decision: `cargo xtask tool-facts DESIGN [N]` takes the Nth top of a corpus design. It empties `target/tool-facts/DESIGN-N/`, then:

- It extracts facts with NVC from the coverage XML (hierarchy, bindings, generate labels), `--dump --elab` (port modes, generic names, literal generic values and defaults) and the VCD (bounds).
- It extracts facts with GHDL from `--dump-rti` (hierarchy, bindings, generics, bounds, alternatives) and `--disp-tree=port` (port modes).
- It normalises both, compares them and writes the raw outputs and both fact sets to that directory.

The fact set compared is the following:

- `scope PATH`: one line per block.
- `instance PATH ENTITY(ARCH)`, or `instance PATH unbound` for an unbound component instance. Following LRM 14.5.4, there is no `scope` line and no port for an unbound instance. The `unbound` line is downto's own convention, which GHDL's output supports and NVC's does not. If one side has an `unbound` line and the other has nothing at that path, the comparison counts it as unknown, not as a disagreement.
- `alternative PATH LABEL`: the alternative label taken by an if or case generate statement.
- `generic PATH NAME VALUE`. VALUE is one of the following:
  - an integer, enumeration literal, character literal or string literal as the tool prints it (GHDL prints every array of characters, `bit_vector` included, as a string literal);
  - a physical value as `N unit` in the primary unit;
  - `?` for a real, which neither tool prints exactly, for a string with a quotation mark inside, which both tools print undoubled, for a negative number without a unit from NVC unless the generic is of type INTEGER, and for any other composite value;
  - `?` for every generic of an NVC instance whose generic map cannot be split in only one way. This applies when the number of positional actuals is not the number of generics, or a named actual names no generic. It also applies when the map has a quotation mark or backslash that does not delimit its only string or its only extended identifier. A wrong value is never given in place of `?`.

  Basic identifiers are in lower case. Extended identifiers keep their case in paths, names and values, because they are distinct by case (LRM 15.4.3, 16.2.5). NVC bounds are `?` for objects whose paths differ only in the case of an extended identifier, because its VCD cannot tell them apart. A fact that is `?` on either side, or on both, counts as unknown and never as agreement.
- `port PATH NAME MODE`.
- `signal PATH NAME`.
- `bounds PATH NAME BOUNDS`. BOUNDS is one of the following:
  - `-` for a scalar;
  - `record` for a record;
  - one parenthesised group of index ranges per array level, followed by `record` when the elements are records, as in `(0 to 1)record`.

Paths use the generate statement label and the value of the generate parameter, as LRM 14.5.3 and 16.2.5 build them. A field a tool does not give is `?`, which the comparison counts apart from agreement and difference. The comparison reports and never votes: a difference goes to standards review, as DT-06 requires.

Not extracted:

- processes, drivers and library names;
- the generics and ports of a block statement's own header;
- the ranges of integer and enumeration signals;
- the bounds of arrays of records from NVC.

NVC generic values stay unknown where its dump gives no literal. The `unsafe` VHPI route is not taken. The next step is a generated wrapper that reads each generic through an external name, with each top elaborated twice: once to learn the hierarchy and once with the wrapper.

The pinned tools on the corpus give the results below. For each design and top, the first two columns give the number of facts with the unknown ones in parentheses, and the other columns give the comparison:

| Design top | NVC | GHDL | same | unknown | differ | NVC only | GHDL only | Cause of the differences |
|---|---|---|---|---|---|---|---|---|
| fifo_sync 3 | 46 (0) | 46 (0) | 46 | 0 | 0 | 0 | 0 | |
| risc_cpu 4 | 110 (0) | 110 (0) | 110 | 0 | 0 | 0 | 0 | |
| hamming_ecc 4 | 23 (0) | 23 (0) | 23 | 0 | 0 | 0 | 0 | |
| backplane_arb 3 | 172 (0) | 172 (0) | 172 | 0 | 0 | 0 | 0 | |
| crc_gen 1 | 144 (13) | 144 (0) | 131 | 13 | 0 | 0 | 0 | |
| cache_dm 3 | 40 (1) | 40 (0) | 39 | 1 | 0 | 0 | 0 | |
| uart 3 | 25 (1) | 25 (0) | 24 | 1 | 0 | 0 | 0 | |
| generate_zoo 3 | 48 (4) | 48 (0) | 44 | 4 | 0 | 0 | 0 | |
| config_zoo 2 | 224 (37) | 224 (1) | 186 | 38 | 0 | 0 | 0 | |
| config_zoo 4 | 176 (16) | 176 (1) | 159 | 17 | 0 | 0 | 0 | |
| soc_config 5 | 81 (1) | 82 (1) | 80 | 2 | 0 | 0 | 0 | Unbound instance |
| generate_zoo 1 | 279 (15) | 282 (0) | 136 | 12 | 1 | 130 | 133 | Enumeration for generate as positions |
| generate_zoo 2 | 319 (24) | 322 (0) | 208 | 21 | 1 | 89 | 92 | Same as generate_zoo 1 |
| generate_zoo 4 | 24 (6) | 26 (0) | 12 | 5 | 0 | 7 | 9 | If generate label lost |
| axis_width_conv 4 | 135 (1) | 138 (0) | 111 | 1 | 0 | 23 | 26 | If generate label lost |
| scrambler_bank 4 | 176 (32) | 184 (0) | 136 | 32 | 0 | 8 | 16 | If generate label lost |
| tree_adder 4 | 189 (15) | 204 (0) | 33 | 1 | 0 | 155 | 170 | If generate label lost, in a recursive design |
| xbar_cfgs 3 | 284 (19) | 289 (4) | 181 | 16 | 0 | 88 | 92 | If generate label lost |
| xbar_cfgs 5 | 114 (7) | 117 (0) | 105 | 8 | 0 | 2 | 4 | If generate label lost |
| xbar_cfgs 4 | 212 (19) | 228 (0) | 186 | 19 | 3 | 4 | 20 | Per-index generate configuration |
| config_zoo 1 | 361 (52) | 383 (2) | 284 | 46 | 3 | 28 | 50 | Per-index generate configuration |
| config_zoo 3 | 176 (25) | 206 (1) | 127 | 18 | 3 | 28 | 58 | Per-index generate configuration |
| soc_config 1 | 268 (4) | 332 (3) | 260 | 5 | 1 | 3 | 66 | Configuration of a later if generate alternative, enumeration for generate |
| soc_config 2 | 250 (4) | 314 (3) | 242 | 5 | 1 | 3 | 66 | Same as soc_config 1 |
| soc_config 3 | 165 (2) | 209 (2) | 159 | 4 | 1 | 3 | 45 | Same as soc_config 1 |
| soc_config 4 | 89 (1) | 110 (1) | 88 | 1 | 0 | 0 | 21 | Configuration of a later if generate alternative |
| mac_cluster 3 | – | 19 (0) | | | | | | GHDL only in the manifest |

Most of the remaining unknowns are NVC generic values that its dump gives as expressions. An array signal whose index type is an enumeration type differs in its bounds, because NVC gives positions. Each run takes 0.7 to 1.7 s, and two runs give identical output.

Consequences:

- The conform stage can compare hierarchy, bindings, generate expansion, port modes, signals and array bounds against both tools today. It can compare generic values in full against GHDL only, and against NVC for literal values, literal defaults and the top's overrides.
- downto's elaboration dump should print the same fact form, so that a comparison is a diff of sorted lines.
- The NVC routes rely on an option documented nowhere and an XML schema the tool reserves the right to change. Moving the pin may break the extractor, which its unit tests on recorded output will show.
- GHDL's RTI dump is the more complete source, but its export limits (base types of resolved subtypes, unbounded ports of unconstrained types) mean that agreement with GHDL alone is not conformance.
- Running to time 0 executes the initial cycle of every process. Every command must exit with status 0. NVC runs with `--exit-severity=failure`, so an assertion of severity failure at time 0 stops its extraction. GHDL runs with `--assert-level=none` and ignores assertions. A design that hangs at time 0 stops extraction at the wall-clock limit.
- GHDL names an unlabelled alternative `B<n>` in upper case while it prints user labels in lower case. Such a name can only be taken for a user label written as an extended identifier.
- Not tried: reading NVC's FST output, GHDL's VPI, and the type attributes NVC writes into VCD as `$attrbegin` records.
- The tool defects above are recorded for the tool shortcoming reports and for standards review.

This record extends 0019 and supersedes no decision.
