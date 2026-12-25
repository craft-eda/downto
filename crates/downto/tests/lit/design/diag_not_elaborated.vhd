-- An instance or generate statement that elaboration stopped at is present
-- and unknown, with the error that is the reason: in its header, in its name,
-- or in a declaration its range or condition reads (DS-6, DS-12).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: unknown 0: the value of constant bad: error, DT0402 at t.vhd:{{[0-9.]+}}: division by zero
-- CHECK-NEXT: unknown 1: what instance a is bound to: error, DT0400 at t.vhd:{{[0-9.]+}}: value 0 is outside the range 1 to 2147483647 of positive (in instance :top:a)
-- CHECK-NEXT: unknown 2: what instance b is bound to: error, DT0202 at t.vhd:{{[0-9.]+}}: no design unit work.nowhere
-- CHECK-NEXT: unknown 3: what generate statement c generates: error, DT0402 at t.vhd:{{[0-9.]+}}: division by zero
-- CHECK-NEXT: unknown 4: what generate statement d generates: error, DT0402 at t.vhd:{{[0-9.]+}}: division by zero
-- CHECK-NEXT: constant bad : type 0 = unknown 0 at
-- CHECK-NEXT: block 1 c in 0: unknown 3 at
-- CHECK-NEXT: block 2 d in 0: unknown 4 at
-- CHECK-NEXT: instance a in block 0: unknown 1 at
-- CHECK-NEXT: instance b in block 0: unknown 2 at
-- FILE: t.vhd
entity leaf is
  generic (
    w : positive);
end entity;
architecture rtl of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  constant bad : natural := 1 / 0;
begin
  a : entity work.leaf generic map (w => 0);
  b : entity work.nowhere;
  c : for i in 0 to bad generate
  end generate;
  d : if bad = 1 generate
    u : entity work.leaf generic map (1);
  end generate;
end architecture;
