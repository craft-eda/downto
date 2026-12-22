-- Each block a generate statement represents elaborates its own copy of
-- the declarations (LRM 14.5.3): an error in one block is reported once,
-- with that block's path, and the other blocks are unaffected.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant t : table(0 to 2) = (5, 6, 7) (0 to 2)
-- CHECK-NEXT:   g(0): for generate
-- CHECK-NEXT:     constant i : integer = 0
-- CHECK-NEXT:     constant v : natural = 5
-- CHECK-NEXT:     constant ok : natural = 0
-- CHECK-NEXT:   g(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:     constant v : natural = 6
-- CHECK-NEXT:     constant ok : natural = 1
-- CHECK-NEXT:   g(2): for generate
-- CHECK-NEXT:     constant i : integer = 2
-- CHECK-NEXT:     constant v : natural = 7
-- CHECK-NEXT:     constant ok : natural = 2
-- CHECK-NEXT:   g(3): for generate
-- CHECK-NEXT:     constant i : integer = 3
-- CHECK-NEXT:     constant v : ?
-- CHECK-NEXT:     constant ok : natural = 3
-- CHECK-NEXT: t.vhd:198..199: error[DT0406]: index 3 is outside the index range 0 to 2 (in instance :top:g(3))
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  type table is array (0 to 2) of natural;
  constant t : table := (5, 6, 7);
begin
  g : for i in 0 to 3 generate
    constant v : natural := t(i);
    constant ok : natural := i;
  begin
  end generate;
end architecture;
