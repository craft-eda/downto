-- The subtype of an object alias must have the type of the object
-- (LRM 6.6.2).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: constant work.p.k : std.standard.integer
-- CHECK-NEXT: alias work.p.a : object std.standard.bit
-- CHECK-NEXT: t.vhd:54..57: error[DT0313]: the subtype of an object alias must have the type of the object: bit is not integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant k : integer := 1;
  alias a : bit is k;
end;
