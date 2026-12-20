-- An index constraint needs an array type (LRM 5.3.2.2).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: subtype work.p.t : std.standard.integer(0 to 3)
-- CHECK-NEXT: t.vhd:28..35: error[DT0309]: an index constraint needs an array type, and integer is an integer type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype t is integer(0 to 3);
end;
