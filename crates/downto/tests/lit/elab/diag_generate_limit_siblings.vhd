-- The blocks of sibling generate statements count against the limit together:
-- the first block beyond it is DT0435, reported once at its statement, and
-- the statements after it are not elaborated. A range that alone has more
-- values than the limit is DT0435 at the range.
-- RUN: not downto elab --max-instances 4 --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   g1(0): for generate
-- CHECK-NEXT:     constant i : integer = 0
-- CHECK-NEXT:   g1(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:   g1(2): for generate
-- CHECK-NEXT:     constant i : integer = 2
-- CHECK-NEXT:   g2(0): not elaborated
-- CHECK-NEXT:   g3: not elaborated
-- CHECK-NEXT:   g4: not elaborated
-- CHECK-NEXT: t.vhd:109..154: error[DT0435]: this generated block is beyond the limit of 4 instances (in instance :top:g2(0))
-- CHECK-NEXT: t.vhd:219..225: error[DT0435]: this generate statement represents 5 blocks, beyond the limit of 4 instances (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
begin
  g1 : for i in 0 to 2 generate
  end generate;
  g2 : for i in 0 to 2 generate
  end generate;
  g3 : for i in 0 to 2 generate
  end generate;
  g4 : for i in 0 to 4 generate
  end generate;
end architecture;
