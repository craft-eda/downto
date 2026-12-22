-- A declaration of a for generate statement is elaborated again in each block
-- (LRM 14.5.3 b). A fault that is the same in every block, as one that does
-- not depend on the parameter, is reported once, with the path of the first
-- block; a fault that depends on it is reported for each block that has it.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   g(0): for generate
-- CHECK-NEXT:     constant i : integer = 0
-- CHECK-NEXT:     constant c : ?
-- CHECK-NEXT:     constant d : natural = 1
-- CHECK-NEXT:   g(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:     constant c : ?
-- CHECK-NEXT:     constant d : natural = 0
-- CHECK-NEXT:   g(2): for generate
-- CHECK-NEXT:     constant i : integer = 2
-- CHECK-NEXT:     constant c : ?
-- CHECK-NEXT:     constant d : ?
-- CHECK-NEXT: t.vhd:119..120: error[DT0400]: value 0 is outside the range 1 to 2147483647 of positive (in instance :top:g(0))
-- CHECK-NEXT: t.vhd:150..155: error[DT0400]: value -1 is outside the range 0 to 2147483647 of natural (in instance :top:g(2))
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
begin
  g : for i in 0 to 2 generate
    constant c : positive := 0;
    constant d : natural := 1 - i;
  begin
  end generate;
end architecture;
