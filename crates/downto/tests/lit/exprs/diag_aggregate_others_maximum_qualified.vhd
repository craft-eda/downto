-- MAXIMUM of an array type is declared with parameters of that type
-- (LRM 5.3.2.4), so an aggregate with others has no index range as its
-- actual even beside a qualified operand of a constrained subtype (LRM
-- 9.3.3.3 a); both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 40..46 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 40..41 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 45..46 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: 141..178 maximum(cw'("0000"), (others => '1')) : std.standard.bit_vector via implicit maximum [std.standard.bit_vector, std.standard.bit_vector] of std.standard.bit_vector
-- CHECK-NEXT: 149..160 cw'("0000") : std.standard.bit_vector qualified
-- CHECK-NEXT: 152..160 ("0000") : std.standard.bit_vector
-- CHECK-NEXT: 153..159 "0000" : std.standard.bit_vector
-- CHECK-NEXT: 162..177 (others => '1') : error
-- CHECK-NEXT: 173..176 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: t.vhd:162..177: error[DT0319]: the index range of an aggregate with others is not determined here: the parameters of the predefined maximum have the base type of bit_vector, which has no index constraint
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype cw is bit_vector(0 to 3);
  function g return cw;
end;
package body p is
  function g return cw is
  begin
    return maximum(cw'("0000"), (others => '1'));
  end;
end;
