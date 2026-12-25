-- What is beyond the limit on instances is unknown: the rest of a generate
-- statement as one region, then each instance and block after it (DS-12,
-- DS-14).
-- RUN: not downto design --top work.top --max-instances 5 t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: unit 1: work.top(rtl)
-- CHECK: type 0: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: what generate statement a generates after its first 2 blocks: error, DT0435 at t.vhd:{{[0-9.]+}}: this generated block is beyond the limit of 5 instances (in instance :top:a(2))
-- CHECK-NEXT: unknown 1: what instance b is bound to: error, DT0435 at t.vhd:{{[0-9.]+}}: this generated block is beyond the limit of 5 instances (in instance :top:a(2))
-- CHECK-NEXT: unknown 2: what block c holds: error, DT0435 at t.vhd:{{[0-9.]+}}: this generated block is beyond the limit of 5 instances (in instance :top:a(2))
-- CHECK-NEXT: block 1 a in 0: for generate, i : type 0 = 0 at
-- CHECK-NEXT: block 2 a in 0: for generate, i : type 0 = 1 at
-- CHECK-NEXT: block 3 a in 0: unknown 0 at
-- CHECK-NEXT: block 4 c in 0: unknown 2 at
-- CHECK-NEXT: instance u in block 1: unit 0 at
-- CHECK-NEXT: instance u in block 2: unit 0 at
-- CHECK-NEXT: instance b in block 0: unknown 1 at
-- FILE: t.vhd
entity leaf is
end entity;
architecture rtl of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  a : for i in 0 to 2 generate
    u : entity work.leaf;
  end generate;
  b : entity work.leaf;
  c : block is
    signal s : bit;
  begin
  end block;
end architecture;
