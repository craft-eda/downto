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
- `downto design` prints the model as text and as canonical JSON, for tests and for consumers that link nothing. Both begin with `downto-design 1`. A change of a member, its order, spelling or meaning raises the version; the arrival of a part that was listed as pending, in its specified form, does not.
- The model covers the whole stage from the start (DS-1 to DS-14), and each unit lists the parts this version does not emit. What is not known is an explicit entry with the diagnostic that explains it, DT0600 where no error does.
- The enumerations of the model are exhaustive rather than marked `#[non_exhaustive]`: a consumer pins a revision, and a new form that it does not handle should fail its build, not reach a wildcard arm.
- Lowering for one consumer stays with that consumer: encodings, inference, flattening and names of cells.
- The stage reads the results of elaboration and elaborates nothing itself. The header of the root is what elaboration computed, so the two cannot disagree.
- A port of the root whose subtype leaves an index range open is unknown with the reason `unconstrained`, and a warning. LRM 14.2 leaves the association of the ports of the root to the implementation, and `elab` accepts such a root, so it stays accepted.

Consequences:

- The public types are a contract. A change to them needs a decision record and a version, and the consumer's pinned revision moves in a pull request of its own.
- A fault or an endless run of the front end is one of the consumer's process. Cancellation and the limits of the stage (DS-14, slice D6) are needed before the consumer runs it in process on designs it does not control.
- The types of later slices are published before anything fills them. Building those slices can show that a type must change; until the first consumer pins a revision with a complete unit, such a change costs a version number and nothing else.
- `downto elab` and its facts are unchanged, and a session that does not ask for a design does no work for it.
- Revert path: the change alters no stored data, so reverting the commit removes the stage.
