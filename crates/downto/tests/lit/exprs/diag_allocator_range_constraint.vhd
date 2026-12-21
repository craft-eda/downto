-- The only constraints of the subtype indication of an allocator are
-- array and record constraints (LRM 9.3.7); both reference tools accept a
-- range constraint, against the text.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: 105..106 x : work.p.ip
-- CHECK-NEXT: 110..134 new integer range 0 to 3 : work.p.ip
-- CHECK-NEXT: 114..134 integer range 0 to 3 : error
-- CHECK-NEXT: 128..134 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 128..129 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 133..134 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: t.vhd:114..134: error[DT0320]: the constraint of an allocator must be an array or record constraint, not a range constraint
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type ip is access integer;
end;
package body p is
  procedure q is variable x : ip; begin x := new integer range 0 to 3; end;
end;
