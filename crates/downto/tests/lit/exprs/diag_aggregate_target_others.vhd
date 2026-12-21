-- An aggregate target has no others choice (LRM 10.6.2.1); both
-- reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 109..115 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 109..110 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 114..115 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 130..151 (0 => x, others => y) : error
-- CHECK-NEXT: 131..132 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 136..137 x : std.standard.bit
-- CHECK-NEXT: 149..150 y : std.standard.bit
-- CHECK-NEXT: 155..156 w : std.standard.bit_vector
-- CHECK-NEXT: t.vhd:130..151: error[DT0321]: an aggregate target must not have an others choice
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
begin
  process
    variable x, y : bit;
    variable w : bit_vector(0 to 1);
  begin
    (0 => x, others => y) := w;
    wait;
  end process;
end;
