-- A subtype declaration names a type mark and a constraint (LRM 6.3); the
-- constraint is kept as written and not evaluated.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: subtype work.p.digit : std.standard.integer range 0 to 9
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype digit is integer range 0 to 9;
end;
