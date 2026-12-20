-- A subtype of a subtype has the base type of its mark (LRM 5.1).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: subtype work.p.digit : std.standard.integer range 0 to 9
-- CHECK-NEXT: subtype work.p.small : work.p.digit range 0 to 3 (base std.standard.integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype digit is integer range 0 to 9;
  subtype small is digit range 0 to 3;
end;
