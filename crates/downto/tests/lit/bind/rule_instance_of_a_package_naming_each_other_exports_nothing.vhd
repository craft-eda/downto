-- A package declares an instance of a generic package that names it back,
-- so the two depend on each other (LRM 13.5), which is reported once. The
-- instance of the other package exports nothing, so a name selected from
-- it is not resolved and not reported again.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: 62..64 pb -> work.pb@package
-- CHECK-NEXT: 65..66 m -> unresolved
-- CHECK: 195..197 ia -> work.pb.ia@package-instance
-- CHECK-NEXT: 198..199 n -> unresolved
-- CHECK: e.vhd:62..64: error[DT0211]: circular dependency: work.pa -> work.pb -> work.pa
-- CHECK-NOT: error
-- FILE: e.vhd
package pa is
  generic (k : integer := 0);
  alias h is work.pb.m;
  constant n : integer := 0;
end package;
package pb is
  package ia is new work.pa;
  constant m : integer := 0;
  alias j is ia.n;
end package;
