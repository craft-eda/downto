-- The subtype of an allocator of an array type is fully constrained (LRM
-- 9.3.7, 5.1), and an element without an index constraint leaves it
-- not; both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: 155..156 x : work.p.mp
-- CHECK-NEXT: 160..175 new mem(0 to 3) : work.p.mp
-- CHECK-NEXT: 164..175 mem(0 to 3) : error
-- CHECK-NEXT: 168..174 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 168..169 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 173..174 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: t.vhd:164..175: error[DT0320]: the subtype of an allocator must be fully constrained, and mem is not
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type mem is array (natural range <>) of bit_vector;
  type mp is access mem;
end;
package body p is
  procedure q is variable x : mp; begin x := new mem(0 to 3); end;
end;
