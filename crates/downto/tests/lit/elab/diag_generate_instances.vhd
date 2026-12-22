-- The limit on instances counts each block a generate statement represents
-- as well as each instance: the first one beyond it is DT0435 and none
-- after it is elaborated. A for generate statement whose range alone has
-- more values than the limit is DT0435 at the statement.
-- RUN: not downto elab --max-instances 4 --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   g(0): for generate
-- CHECK-NEXT:     constant i : integer = 0
-- CHECK-NEXT:     u: work.leaf(a)
-- CHECK-NEXT:   g(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:     u: not elaborated
-- CHECK-NEXT:   g(2): not elaborated
-- CHECK-NEXT:   huge: not elaborated
-- CHECK-NEXT: t.vhd:182..191: error[DT0435]: this instance is beyond the limit of 4 instances (in instance :top:g(1):u)
-- CHECK-NEXT: t.vhd:227..236: error[DT0435]: this generate statement represents 1001 blocks, beyond the limit of 4 instances (in instance :top)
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
  g : for i in 0 to 2 generate
    u : entity work.leaf;
  end generate;
  huge : for i in 0 to 1000 generate
  end generate;
end architecture;
