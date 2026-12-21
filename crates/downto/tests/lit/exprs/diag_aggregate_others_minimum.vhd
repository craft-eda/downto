-- MINIMUM of an array type is declared with parameters of that type,
-- whose base type has no index constraint even for a constrained subtype
-- (LRM 5.3.2.4, 5.3.2.1), so an aggregate with others has no index range as
-- its actual (LRM 9.3.3.3 a); both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 40..46 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 40..41 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 45..46 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: 159..186 minimum(v, (others => '1')) : std.standard.bit_vector via implicit minimum [std.standard.bit_vector, std.standard.bit_vector] of std.standard.bit_vector
-- CHECK-NEXT: 167..168 v : std.standard.bit_vector
-- CHECK-NEXT: 170..185 (others => '1') : error
-- CHECK-NEXT: 181..184 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: t.vhd:170..185: error[DT0319]: the index range of an aggregate with others is not determined here: the parameters of the predefined minimum have the base type of bit_vector, which has no index constraint
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype cw is bit_vector(0 to 3);
  function f (v : cw) return cw;
end;
package body p is
  function f (v : cw) return cw is
  begin
    return minimum(v, (others => '1'));
  end;
end;
