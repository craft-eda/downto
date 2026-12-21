-- The subtype indication of an allocator of an array type must be
-- constrained (LRM 9.3.7); both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: 128..129 r : work.p.row_ptr
-- CHECK-NEXT: 133..147 new bit_vector : work.p.row_ptr
-- CHECK-NEXT: 137..147 bit_vector : error
-- CHECK-NEXT: t.vhd:137..147: error[DT0320]: the subtype of an allocator must be fully constrained, and bit_vector is not
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type row_ptr is access bit_vector;
end;
package body p is
  procedure q is
    variable r : row_ptr;
  begin
    r := new bit_vector;
  end;
end;
