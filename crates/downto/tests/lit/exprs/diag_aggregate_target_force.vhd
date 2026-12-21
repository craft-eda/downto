-- The target of a simple force assignment is not an aggregate (LRM
-- 10.5.2.1); both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 87..93 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 87..88 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 92..93 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 124..132 (s0, s1) : error
-- CHECK-NEXT: 125..127 s0 : deferred (context)
-- CHECK-NEXT: 129..131 s1 : deferred (context)
-- CHECK-NEXT: 142..143 w : std.standard.bit_vector
-- CHECK-NEXT: t.vhd:124..132: error[DT0321]: the target of a simple force assignment must not be an aggregate
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
  signal s0, s1 : bit;
  signal w : bit_vector(0 to 1);
begin
  process
  begin
    (s0, s1) <= force w;
    wait;
  end process;
end;
