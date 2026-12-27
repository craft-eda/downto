# 0070 • Protected objects and access values of the design

Status: proposed. Nothing here is approved for implementation until the owner accepts the record.

Context: [0066](0066-subprograms-of-the-design.md) gave the design its subprogram bodies and left two groups out: methods, because no table holds the private variables of a protected object, and access values. They are the two largest groups of unknowns that the format has no form for, or that the stage does not fill. Of the 896 unknowns in the 438 designs of the corpus 226 are methods, 208 are objects of an access type, and 60 are expressions that read or make an access value. This record decides their forms. DS-15 and DS-16 specify them.

| Unknown | Count | Where it comes from |
|---|---|---|
| Access type of an object | 208 | 106 parameters of STD.TEXTIO, 102 variables and parameters of the designs |
| Access value | 60 | 40 literals `null`, 12 names with `.all`, 8 allocators |
| Method | 226 | 174 of types in packages and architectures, 52 of types in package instances |

The model already has part of the forms: an access type with its designated subtype, `null`, a dereference, `deallocate` as a predefined operation, a call with the protected object before the method. It lacks the state of a protected object, the place of a method, and the subtype of the object an allocator creates.

## What the language says

- **Creation.** An object of a protected type is created by elaborating the declarations of the body in order, so each object has its own instance of every variable there (LRM 14.4.2.5). Elaborating the body alone creates nothing (LRM 14.4.2.3).
- **Where.** A shared variable is of a protected type, and stands in an entity, architecture, block, generate statement or a package outside processes, subprograms and protected type bodies. A variable of a process, subprogram or protected type body can be of a protected type too, but not of the one whose body it is in (LRM 6.4.2.4). The body of a protected type can declare further protected types (LRM 5.6.3). No array or record holds a protected object (LRM 5.3.1), and no generic type denotes a protected type (LRM 6.4.2.4, note 6).
- **Use.** A protected object has no value to assign (LRM 10.6.2.1). It is named before a method (LRM 8.3) or passed to a parameter of mode `inout`, by reference (LRM 4.2.2.2).
- **Exclusion.** A call of a method waits until it alone has the object that stands before the method, and gives it back when the body is done (LRM 4.3, 14.6). Nothing that runs in a method can execute a wait statement (LRM 10.2).
- **Access values.** Only variables have an access type (LRM 5.4.1). Constants, signals, generics, ports, attributes and the elements of files have none, nor an element of one (LRM 5.5.1, 6.4.2.2, 6.4.2.3, 6.5.2, 6.7), and neither have the parameters and results of a method (LRM 5.6.2). Such a parameter is passed by copy (LRM 4.2.2.2), so both copies designate one object.
- **Allocation.** An allocator elaborates its subtype or evaluates its qualified expression, creates the object, gives it its value, and returns what designates it (LRM 9.3.7, 14.6). An array has the index ranges the allocator gives it (LRM 5.3.2.2, 9.3.7). The object lasts at least as long as some name can reach it, unless it is deallocated (LRM 9.3.7).

## Methods and the private variables

Alternatives:

- **The existing forms with the object as a scope.** The private variables are objects of the unit. A method is a callee whose place is the state that declares them, as the place of a subprogram of a process is that process. The call names the object, and the variables a method names are those of that object.
- **The existing forms with a parameter.** Each method gets a first parameter for the object, and a private variable is a member of it. Everything is explicit, but parameters and arguments no longer match the declaration, the signature or DS-10, and names need a form that the source does not have. A subprogram declared in a method would reach the variables through the parameter of another callee all the same.
- **Tables of their own for protected types, methods and calls.** A method has a shape, parameters, local objects, statements and limits like any callee, so each consumer, and each rule of DS-10, would exist twice.
- **Methods as operations without a body.** The consumer would have to analyse VHDL to know what they do.

Decision: the first. It adds one table, `states`, and one kind of place. How a body reaches what is declared around it is a rule consumers have already.

## One state for each object, or for each type

Alternatives:

- Copy the variables for each object, and with them each method, as a method would name the variables of one object. Two objects of one type double the text. A parameter of a protected type can be any object, so its methods would still need the general form. Two types whose bodies hold objects of each other would have no end.
- One entry for each protected type and place that elaborates it, which says what each object of the type has.

Decision: the second. The entry of a type leads to its state, so an object, a parameter and a private variable find it in the same way. The place counts for the reason it does for callees (0066): a type in a generate statement can read the parameter of its block, and one in a subprogram what the call gives. A type that the body of another declares has the state of that one as its place, and its methods can name the variables and subprograms there. What such a name means is the object of the state that declares it, which is the caller's own or one around it, as a nested subprogram reaches the variables of those around it. To take the caller's object always would give a method of the inner type the wrong one.

Two types can have private variables of each other. The table is finite, but no object of either is ever completely created (LRM 14.4.2.5), so DS-15 warns a consumer that reserves storage. The initial value of a private variable is a value where it is the same for all objects, and otherwise an expression, evaluated when an object is created.

## Which object it is

A consumer must be able to tell that two calls work on one object. An object declared in the unit or in a protected type body has an entry in `objects`, and one of a library package has one in `globals`, whose path is the same in every unit. What the entry stands for follows from where it is declared: once for each instance of the unit, for each call of a callee, for each object that has the state. A parameter stands for the object of its argument.

A generic package gives a unit names for the declarations of an instance made elsewhere (LRM 6.5.5). Where the generic names that instance, a shared variable reached through it is the one of the instance. Where it gives only the uninstantiated package with its generics (DS-4), nothing says which instance it was, and two units could name one object without a consumer noticing. Alternatives: a name that hides this, a new form for objects of the design entity around the unit, or an unknown. Decision: the unknown, until the slice that adds that form for callees too (D4b). No design of the corpus has one.

A method can also be reached by a name that shows no object: an alias of the subprogram (LRM 6.6.3), or a generic subprogram with a method as its actual (LRM 6.5.4). The object is then in the declaration of the alias or in the generic map. The entry of a generic subprogram has a declaration only (DS-4), which is the same for `a.step` and `b.step`, so two instances could share a unit that has lost the object. Alternatives: the object in the call and in the entry of the generic, which can be one of another unit and must tell units apart; or an unknown. Decision: the unknown, which keeps the units apart by DS-2. The form for objects around the unit (D4b) would serve the generic as well.

## Access values

Alternatives:

- **Heap cells as named objects**, one for each allocator. A pass over the design could then follow each pointer. But an allocator in a loop or in a subprogram creates any number of objects, so an entry would stand for many, and which of them a variable designates depends on the run. The stage would have to analyse aliases, and its answer would be an approximation that looks like a fact.
- **Opaque access values** with the operations the language has. A variable holds a value. An allocator makes one, a dereference leads to the object, `=` compares two, `deallocate` ends one.
- **An unknown for each process and subprogram with an access value**, as no hardware follows from it. A testbench needs them, and a consumer could not tell a construct it refuses from one the tool lacks.

Decision: the second. The only access value written out is `null`. Every implicit dereference is written out, as other implicit conversions are (DS-9): `p.key` is the element `key` of `p.all`. A name through an access value then has the one new step where it can fail, on `null` (LRM 8.1).

### The object an allocator creates

The form of the model has the initial value alone. For `new bit_vector(1 to n)` the range is lost. The bounds of a subtype in the table read only what cannot change after a declaration (DS-3), and `n` can be a variable, read each time the allocator is evaluated. Alternatives:

- A *bound* of the callee, as for a declaration. It belongs to the elaboration of a declaration, and an allocator in a condition or a loop is evaluated where it stands and as often.
- An assignment to such a bound before the statement. The order with other parts of the expression would be another, and the assignment would run where a short-circuit operator leaves the allocator out (LRM 9.2.1).
- The subtype of the object on the allocator, with its dynamic index ranges beside it, as a slice has its range.

Decision: the third. A subtype with static ranges is complete in the table and the list is empty.

## Version

The version of the format becomes 6. By the rule of DS-1 a member or variant that is added or changed raises it, and this record adds the table `states` and the place `state`, of subprograms and of states, gives the variant `protected` a member, and changes `allocate`. That access types, `null` and dereferences become known does not raise it, as version 5 has their forms. All new forms arrive with the first slice that needs one (D4d), so consumers adapt once; what the next slice fills is unknown until then.

## Consequences

- 494 of the 896 unknowns go. Some bodies then show unknowns of other groups that nobody saw before.
- A process that uses access values or shared variables is in the design in full. The stage does not judge whether hardware follows from it (DS-1). IEEE Std 1076.6-2004 does not support access types and allocators for synthesis (8.3.3, 8.7.3.6). A consumer that agrees finds them by an entry of kind `access`, `allocate` or `dereference`, and refuses with the place it has.
- A consumer that runs the design needs storage for allocated objects and an order for calls on one object. That order is not given by the language (LRM 6.4.2.4, note 4), and the design claims none.
- Entries of `types` can refer to later ones through an access type, and types and states to each other. A consumer that walks them recursively has to mark what it has seen.
- Fixtures that record the unknowns of these groups change with the slice that removes them.
- Amends [0059](0059-typed-design-for-consumers.md), which left protected variables open, and the list of what is not lowered in 0066. DS-12 and the version in DS-1 change with the slices.
- Revert path: the stage stores nothing outside a session, so reverting a slice restores the version before it.

## What stays unknown

- Which object an access value designates, how many an allocator creates and whether a name reaches one that was deallocated. The design does not claim to know, so these have no entry.
- A method that is an instance of a generic subprogram (LRM 4.4, 5.6.2), and a method of a package instance that a design entity around the unit declares (D4b).
- A call of a method by an alias of the subprogram, and what a generic subprogram denotes whose actual or default is a method, with the calls of it.
- A shared variable that an external name denotes, until the slice of external names.
- What an error leaves open: a protected type without a body, or a private variable without a subtype. The reason is that error.

## What the text does not settle

These are readings, applied as stated until the owner decides otherwise.

- **A method called without a prefix** by another subprogram of the same body. LRM 14.6 speaks of the object that the prefix denotes, and there is none. The call works on the object of the caller, which already has it to itself.
- **The name of a protected type as a prefix in its own body**, as in `counter.step(1)`. LRM 8.3 counts a protected type definition among the constructs whose name can stand there. LRM 12.3 leaves protected types out of the rule that makes what such a construct declares visible by selection, and its item s makes a method so only after the name of an object. The tool follows LRM 12.3 and reports DT0215.
- **A call on an object that is in use by its own caller**, as in `x.add(x, y)` where the body of `add` calls a method of its first parameter. LRM 14.6 has the call wait for an object that is only free after it. Its note 2 speaks of deadlock between processes, not of this case. The design gives the calls as they are.
- **The use of an object after its deallocation** through another access value. LRM 5.4.3 calls the storage invalid in a note and does not make the use an error ([0034](0034-access-protected-files-textio.md)).

## Open questions for the owner

1. **How does a method name its private variables?**
   - (a) As objects that belong to the state, with the object given by the call: `held := (held + by)`.
   - (b) As members of a parameter that the tool adds: `self.held := (self.held + by)`.
   - (b) saves a consumer that emits functions one rewriting step. It gives methods a parameter their signature lacks. Recommendation: (a), the rule consumers have for the variables of a process.
2. **How often are the private variables listed?**
   - (a) Once for each type and place, where a place can be the state of another type.
   - (b) Once for each object, with methods of its own.
   - (b) lets a consumer give each variable storage without looking at the type, and prints every method again for every object. It has no end for types that hold each other. Recommendation: (a).
3. **One new version or two?**
   - (a) Version 6 has all new forms with D4d. Allocators are unknown for one slice more.
   - (b) Version 6 for protected objects, 7 for allocators.
   - Consumers adapt once with (a), before they see an `allocate` filled. Recommendation: (a).
4. **Is exclusive access visible in the output?**
   - (a) No. The specification says that a call with an object has it to itself until it returns.
   - (b) A mark on each such call.
   - The mark would say what the member `object` says. No method can suspend, so a consumer that runs one process at a time has nothing to do. Recommendation: (a).
5. **Where are index ranges of an allocator that are not static?**
   - (a) On the allocator: `new type 5 (1 to n)`.
   - (b) In objects that are assigned before the statement.
   - (b) keeps every range in the table of subtypes, and evaluates it in another order, or where the source does not. Recommendation: (a).
6. **A shared variable reached through a generic package whose instance the format does not name, and a method reached by an alias or a generic subprogram.**
   - (a) Unknown, with a DT0600.
   - (b) What the source names, as for signals now, without a word on which object it is.
   - (c) The object in the call, and in the entry of the generic subprogram as part of what tells units apart.
   - (b) shows more and lets a consumer take one object for two. (c) needs a form for objects of the design entity around the unit. Recommendation: (a), and (c) with that form in D4b.
7. **Does the design say which processes no hardware follows from?**
   - (a) No. A consumer looks for the forms it does not support.
   - (b) A mark on each process that uses access values, files or shared variables.
   - (b) saves each consumer a walk and puts a rule of synthesis in a stage that has none. Recommendation: (a). The word-level stage under discussion would refuse such processes itself.
8. **What of a protected type is listed that nothing uses?**
   - (a) All private objects, and the methods that are called.
   - (b) All methods too.
   - (b) shows a dead method. It needs a call shape that nothing gives, and other subprograms that nobody calls are not listed (DS-10). Recommendation: (a).
