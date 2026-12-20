-- An operator symbol in the place of a type mark lowers as a name, so every
-- node has a source map entry; name resolution rejects it. One that names no
-- operator is DT0110.
-- RUN: not downto hir p.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 signal s : (subtype "and")
-- CHECK-NEXT: 1 signal t : (subtype "foo" (range (to 0 1)))
-- CHECK-NEXT: p.vhd:46..51: error[DT0110]: operator symbol "foo" does not name an operator
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  signal s : "and";
  signal t : "foo" range 0 to 1;
end;
