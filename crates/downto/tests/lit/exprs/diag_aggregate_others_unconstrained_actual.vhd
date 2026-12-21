-- An aggregate with others has no index range as the actual of a formal
-- whose subtype has no index constraint (LRM 9.3.3.3 a); both reference
-- tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: 142..160 q((others => '0')) : procedure via work.p.q
-- CHECK-NEXT: 144..159 (others => '0') : error
-- CHECK-NEXT: 155..158 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: t.vhd:144..159: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  procedure q (v : bit_vector);
end;
package body p is
  procedure q (v : bit_vector) is begin end;
  procedure t is
  begin
    q((others => '0'));
  end;
end;
