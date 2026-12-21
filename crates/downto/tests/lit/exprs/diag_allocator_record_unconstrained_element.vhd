-- The subtype of an allocator of a record type is fully constrained (LRM
-- 9.3.7, 5.1), and an element without an index constraint leaves it
-- not; both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: 150..151 x : work.p.rp
-- CHECK-NEXT: 155..162 new rec : work.p.rp
-- CHECK-NEXT: 159..162 rec : error
-- CHECK-NEXT: t.vhd:159..162: error[DT0320]: the subtype of an allocator must be fully constrained, and rec is not
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type rec is record a : bit_vector; end record;
  type rp is access rec;
end;
package body p is
  procedure q is variable x : rp; begin x := new rec; end;
end;
