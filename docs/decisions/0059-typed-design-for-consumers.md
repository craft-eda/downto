# 0059 • A typed, versioned design for consumers

Context: downto is the VHDL front end of SiliconCraft, which links it as a Rust library at a pinned revision. An adapter on that side converts the elaborated design into the consumer's exchange model and Word IR; hardware inference stays there (DT-01, DT-05). `elab` gives a report made for people and for comparison with other tools: names and values as text, no statement bodies, no resolved references. A consumer that parsed it would have to analyse VHDL again. The internal results of the queries hold all that is needed, but they change with the implementation and refer to database keys.

Alternatives:

- A library with a typed API, linked by the consumer. There is one process, no serialisation, and the compiler checks both sides against one definition. The consumer is bound to the Rust types, a fault or a long run of the front end is one of the host's process, and every change of a public type is a change for the consumer.
- A worker process that exchanges text. Faults, memory and cancellation are isolated by the operating system, and the consumer can be written in any language. Large designs are serialised and parsed again on every run, both sides maintain a schema, and nothing is shared between an edit and the next run unless the worker keeps its state.
- Emit the consumer's exchange format directly. No adapter is needed. The front end would then own bit encodings, the inference of registers and memories and the consumer's versioning, against DT-01, and a second consumer would need a second back end.
- Publish the internal results, HIR and typed bodies, as they are. Nothing new is built, but the consumer would repeat elaboration and substitution, and every internal change would break it.

Decision:

- The module `downto::design` is a public, typed data model, and `Session::design` returns it. A `Design` has one unit per specialisation, and each unit owns flat tables addressed by index, so no walk of a design needs recursion. It holds no database key, no syntax node and no Salsa type.
- A unit holds no byte offset. The table of places and the diagnostics that explain its unknowns stand beside it. A unit is shared, and equal across edits that only move text.
- `downto design` prints the model as text and as canonical JSON, for tests and for consumers that link nothing. Both begin with `downto-design 1`. Any change of the format, an added member or variant included, raises the version; the arrival of a part that was listed as pending, in its specified form, does not. The JSON is derived from the types by one rule, and a unit built by hand with every variant fixes the form of the parts nothing emits yet.
- The model covers the whole stage from the start (DS-1 to DS-14), and each unit lists the parts this version does not emit. What is not known is an explicit entry with the diagnostic that explains it, DT0600 where no error does.
- A declaration is an entry of a table, identified by library and path through the package instances around it. The name of the uninstantiated package would merge the types of its instances, against LRM 4.9 and 6.2.
- An overloaded declaration has its signature in the path (LRM 4.5.3): the base types of its parameters and result, by their own identity. A number in the order of the source, which the first draft had, is shorter, but a new overload before a declaration would change its identity, and a consumer that keeps what it derived from one would take it for another. The signature is the one the uninstantiated package gives, because the actuals of an instance can make two signatures equal (LRM 12.3, note 4).
- A signature refers to entries of the table, so nested ones cost no more than flat ones, and `Unit::expanded_name` writes the identity out as a text that is comparable across units and designs.
- The actual of a generic package is a library instance by its declaration, or the uninstantiated package with the values of its generics. The header elaboration makes holds the same two forms ([0055](0055-packages-in-the-hierarchy.md)). To name the instance of the enclosing design entity would keep units apart that are elaborated alike.
- Where a value can be fixed or depend on the run of the design, the model has both forms: initial values, index ranges and bounds. The first draft had the static form alone and could not describe the body of a subprogram.
- Operators, functions and procedures are called in one form, whose callee is a subprogram of the design or an operation by its identity.
- A constant keeps its identity: a composite one is named where it is read and has its value once, a scalar one is replaced by its value.
- The value of a static argument is part of a call shape only where a subtype or loop range depends on it. Taking every static argument would give a copy of the body per value, and taking none would leave ranges such as those of `to_unsigned` unknown.
- What an error causes cites the error and adds no warning. Evaluation says that it stopped, not why, so the stage follows the names in the declaration to the nearest error.
- A contradiction between the results of earlier stages is an error of the tool, DT0601, with no design, never a default in its place.
- The enumerations of the model are exhaustive rather than marked `#[non_exhaustive]`: a consumer pins a revision, and a new form that it does not handle should fail its build, not reach a wildcard arm.
- Lowering for one consumer stays with that consumer: encodings, inference, flattening and names of cells.
- The stage reads the results of elaboration and elaborates nothing itself. The header of the root is what elaboration computed, so the two cannot disagree.
- A port of the root whose subtype leaves an index range open is unknown with the reason `unconstrained`, and a warning. LRM 14.2 leaves the association of the ports of the root to the implementation, and `elab` accepts such a root, so it stays accepted.

Consequences:

- Open until the slice that emits them: how a unit refers to the actual of a generic subprogram, which can be a subprogram of the unit around it, and where the subtypes of a unit get the declarations of an actual type from, which the header of a unit does not hold (D2); variables of a protected type, whose own variables no table holds yet, and shared ones of a package among them (D4); and whether the waveform of a guarded assignment needs a form of its own (D3).
- A signature does not tell every pair of declarations apart. It is `unknown` where typing gives a declaration no profile because a type mark of it denotes no type, which an error reports. An error can declare the same profile twice in one region (DT0208). Two generic subprograms can differ in nothing but the generic types they declare themselves, such as `f generic (type t) parameter (x : t)` beside one with the generics in another order. These cases carry a number, `homograph`, that counts the declarations with the same name and signature in the order of the source. Within one state of the sources it makes the identity unique. Across edits the identity of the second and later ones is not stable, and a number above 0 or an `unknown` signature says so.
- The public types are a contract. A change to them needs a decision record and a version, and the consumer's pinned revision moves in a pull request of its own.
- A fault or an endless run of the front end is one of the consumer's process. Cancellation and the limits of the stage (DS-14, slice D6) are needed before the consumer runs it in process on designs it does not control.
- The types of later slices are published before anything fills them. Building those slices can show that a type must change; until the first consumer pins a revision with a complete unit, such a change costs a version number and nothing else.
- `downto elab` and its facts are unchanged, and a session that does not ask for a design does no work for it.
- Revert path: the change alters no stored data, so reverting the commit removes the stage.
