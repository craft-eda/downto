-- Within its own full declaration a type is not yet declared: name
-- resolution reports the use once (DT0213), and typing adds nothing.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.t : incomplete
-- CHECK-NEXT: type work.p.t : untyped (unresolved)
-- CHECK-NEXT: t.vhd:53..54: error[DT0213]: t is used before its declaration
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type t;
  type t is array (0 to 1) of t;
end;
