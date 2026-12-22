-- A block statement counts against the limit on instances: the first block
-- beyond it is DT0435, at its statement, and is not elaborated.
-- RUN: not downto elab --max-instances 2 --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.leaf(a)
-- CHECK-NEXT:   b: not elaborated
-- CHECK-NEXT: t.vhd:162..192: error[DT0435]: this block is beyond the limit of 2 instances (in instance :top:b)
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
  b : block
  begin
  end block;
end architecture;
