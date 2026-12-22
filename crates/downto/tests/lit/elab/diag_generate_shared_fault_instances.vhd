-- A fault of a generate statement that is the same in each of its blocks is
-- reported once in each instance of the design entity that holds it, with
-- the path of the instance's first block.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u1: work.leaf(a)
-- CHECK-NEXT:     g(0): for generate
-- CHECK-NEXT:       constant i : integer = 0
-- CHECK-NEXT:       constant c : ?
-- CHECK-NEXT:     g(1): for generate
-- CHECK-NEXT:       constant i : integer = 1
-- CHECK-NEXT:       constant c : ?
-- CHECK-NEXT:   u2: work.leaf(a)
-- CHECK-NEXT:     g(0): for generate
-- CHECK-NEXT:       constant i : integer = 0
-- CHECK-NEXT:       constant c : ?
-- CHECK-NEXT:     g(1): for generate
-- CHECK-NEXT:       constant i : integer = 1
-- CHECK-NEXT:       constant c : ?
-- CHECK-NEXT: t.vhd:119..120: error[DT0400]: value 0 is outside the range 1 to 2147483647 of positive (in instance :top:u1:g(0))
-- CHECK-NEXT: t.vhd:119..120: error[DT0400]: value 0 is outside the range 1 to 2147483647 of positive (in instance :top:u2:g(0))
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
end entity;
architecture a of leaf is
begin
  g : for i in 0 to 1 generate
    constant c : positive := 0;
  begin
  end generate;
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u1 : entity work.leaf;
  u2 : entity work.leaf;
end architecture;
