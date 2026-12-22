-- An instance and the blocks of a for generate statement count against the
-- limit on instances together; the first block beyond it is DT0435, reported
-- once at its generate statement, and nothing after it is elaborated.
-- RUN: not downto elab --max-instances 3 --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.leaf(a)
-- CHECK-NEXT:   g(0): for generate
-- CHECK-NEXT:     constant i : integer = 0
-- CHECK-NEXT:   g(1): not elaborated
-- CHECK-NEXT: t.vhd:162..206: error[DT0435]: this generated block is beyond the limit of 3 instances (in instance :top:g(1))
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.leaf;
  g : for i in 0 to 2 generate
  end generate;
end architecture;
