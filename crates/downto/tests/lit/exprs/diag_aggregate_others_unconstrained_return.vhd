-- An aggregate with others has no index range as the value returned by a
-- function whose result subtype has no index constraint (LRM 9.3.3.3 d);
-- both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: 121..136 (others => '0') : error
-- CHECK-NEXT: 132..135 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: t.vhd:121..136: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function f return bit_vector;
end;
package body p is
  function f return bit_vector is
  begin
    return (others => '0');
  end;
end;
