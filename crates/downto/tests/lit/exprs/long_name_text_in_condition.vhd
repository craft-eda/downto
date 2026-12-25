-- The line that shows the conversion of a condition (LRM 9.2.9) is no
-- expression, so it does not count among those that enclose a name: here,
-- the prefix of 7 slices is enclosed by 63 expressions and stays whole.
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK:   162..718 ?? v(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1) : condition via implicit "??" [std.standard.bit] of std.standard.bit
-- CHECK:   162..227 v(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6) : std.standard.bit_vector slice
-- CHECK-NEXT:   162..219 v(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6) : std.standard.bit_vector slice
-- CHECK-NEXT:   162..211 v(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6 ... : std.standard.bit_vector slice
-- CHECK-NEXT:   162..203 v(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6 ... : std.standard.bit_vector slice
-- CHECK-NEXT:   162..195 v(1 to 6)(1 to 6)(1 to 6)(1 to 6) : std.standard.bit_vector slice
-- CHECK-NEXT:   162..187 v(1 to 6)(1 to 6)(1 to 6) : std.standard.bit_vector slice
-- CHECK-NEXT:   162..179 v(1 to 6)(1 to 6) : std.standard.bit_vector slice
-- CHECK-NEXT:   162..171 v(1 to 6) : std.standard.bit_vector slice
-- CHECK-NEXT:   162..163 v : std.standard.bit_vector
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  function f return bit_vector;
end package;
package body p is
  function f return bit_vector is
    variable v : bit_vector(1 to 6);
  begin
    if v(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1 to 6)(1) then
      null;
    end if;
    return v;
  end function;
end package body;
