-- An alias of an object does not denote a type.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: constant work.p.k : std.standard.integer
-- CHECK-NEXT: alias work.p.a : object std.standard.integer
-- CHECK-NEXT: constant work.p.c : untyped (not-a-type)
-- CHECK-NEXT: t.vhd:73..74: error[DT0301]: alias a does not denote a type or subtype
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant k : integer := 1;
  alias a is k;
  constant c : a := 0;
end;
