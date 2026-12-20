-- A type mark must denote a type or subtype (LRM 6.3); name resolution
-- reports a constant used as one.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: constant work.p.k : std.standard.integer
-- CHECK-NEXT: signal work.p.s : untyped (not-a-type)
-- CHECK-NEXT: t.vhd:55..56: error[DT0218]: k denotes constant k, not a type or subtype
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant k : integer := 1;
  signal s : k;
end;
