-- The blocks of a for generate statement and the instances in them count
-- against the limit together, in the order of the walk: the first one beyond
-- it is DT0435, reported once, and nothing after it is elaborated.
-- RUN: not downto elab --max-instances 4 --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   g(0): for generate
-- CHECK-NEXT:     constant i : integer = 0
-- CHECK-NEXT:     u: work.leaf(a)
-- CHECK-NEXT:       generic k : integer = 0
-- CHECK-NEXT:   g(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:     u: not elaborated
-- CHECK-NEXT:   g(2): not elaborated
-- CHECK-NEXT: t.vhd:212..221: error[DT0435]: this instance is beyond the limit of 4 instances (in instance :top:g(1):u)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (k : integer := 0);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  g : for i in 0 to 2 generate
    u : entity work.leaf generic map (k => i);
  end generate;
end architecture;
