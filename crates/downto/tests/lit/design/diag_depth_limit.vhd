-- An instance beyond the limit on depth is unknown and cites the report of
-- the limit; the units above it are complete (DS-12, DS-14).
-- RUN: not downto design --top work.r --max-depth 2 t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.r(rtl)
-- CHECK: unit 0: work.r(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: unknown 0: what instance u is bound to: error, DT0434 at t.vhd:{{[0-9.]+}}: this instance is at depth 3, deeper than the limit of 2 (in instance :r:more:u:more:u:more:u)
-- CHECK-NEXT: generic n : type 0 = 3 at
-- CHECK-NEXT: block 1 more in 0: alternative 0 at
-- CHECK-NEXT: instance u in block 1: unknown 0 at
-- CHECK: unit 1: work.r(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: generic n : type 0 = 4 at
-- CHECK-NEXT: block 1 more in 0: alternative 0 at
-- CHECK-NEXT: instance u in block 1: unit 0 at
-- CHECK: unit 2: work.r(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: generic n : type 0 = 5 at
-- CHECK-NEXT: block 1 more in 0: alternative 0 at
-- CHECK-NEXT: instance u in block 1: unit 1 at
-- FILE: t.vhd
entity r is
  generic (
    n : natural := 5);
end entity;
architecture rtl of r is
begin
  more : if n > 0 generate
    u : entity work.r generic map (n - 1);
  end generate;
end architecture;
