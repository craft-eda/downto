-- A loop parameter hides an outer homograph inside the loop only (LRM 10.10,
-- 12.3); after the loop the process variable is visible again.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 80..87 integer -> std.standard.integer@type
-- CHECK-NEXT: 108..115 integer -> std.standard.integer@type
-- CHECK-NEXT: 161..164 sum -> work.e(a).process#1.sum@variable
-- CHECK-NEXT: 168..171 sum -> work.e(a).process#1.sum@variable
-- CHECK-NEXT: 174..175 i -> work.e(a).process#1.loop.i@loop-parameter
-- CHECK-NEXT: 195..196 i -> work.e(a).process#1.i@variable
-- CHECK-NEXT: 200..203 sum -> work.e(a).process#1.sum@variable
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
begin
  process
    variable i : integer;
    variable sum : integer := 0;
  begin
    for i in 1 to 4 loop
      sum := sum + i;
    end loop;
    i := sum;
    wait;
  end process;
end architecture;
