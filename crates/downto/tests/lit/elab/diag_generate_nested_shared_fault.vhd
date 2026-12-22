-- Within one instance, a fault of a declaration of a generate statement is
-- reported once for each distinct report, with the path of the first block
-- that has it, also when the statement is nested in another generate
-- statement: the fault that depends on no parameter once, and one that
-- depends on them once for each value it reports.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   outer(0): for generate
-- CHECK-NEXT:     constant j : integer = 0
-- CHECK-NEXT:     inner(0): for generate
-- CHECK-NEXT:       constant i : integer = 0
-- CHECK-NEXT:       constant c : ?
-- CHECK-NEXT:       constant d : natural = 2
-- CHECK-NEXT:     inner(1): for generate
-- CHECK-NEXT:       constant i : integer = 1
-- CHECK-NEXT:       constant c : ?
-- CHECK-NEXT:       constant d : natural = 1
-- CHECK-NEXT:   outer(1): for generate
-- CHECK-NEXT:     constant j : integer = 1
-- CHECK-NEXT:     inner(0): for generate
-- CHECK-NEXT:       constant i : integer = 0
-- CHECK-NEXT:       constant c : ?
-- CHECK-NEXT:       constant d : natural = 1
-- CHECK-NEXT:     inner(1): for generate
-- CHECK-NEXT:       constant i : integer = 1
-- CHECK-NEXT:       constant c : ?
-- CHECK-NEXT:       constant d : natural = 0
-- CHECK-NEXT:   outer(2): for generate
-- CHECK-NEXT:     constant j : integer = 2
-- CHECK-NEXT:     inner(0): for generate
-- CHECK-NEXT:       constant i : integer = 0
-- CHECK-NEXT:       constant c : ?
-- CHECK-NEXT:       constant d : natural = 0
-- CHECK-NEXT:     inner(1): for generate
-- CHECK-NEXT:       constant i : integer = 1
-- CHECK-NEXT:       constant c : ?
-- CHECK-NEXT:       constant d : ?
-- CHECK-NEXT:   outer(3): for generate
-- CHECK-NEXT:     constant j : integer = 3
-- CHECK-NEXT:     inner(0): for generate
-- CHECK-NEXT:       constant i : integer = 0
-- CHECK-NEXT:       constant c : ?
-- CHECK-NEXT:       constant d : ?
-- CHECK-NEXT:     inner(1): for generate
-- CHECK-NEXT:       constant i : integer = 1
-- CHECK-NEXT:       constant c : ?
-- CHECK-NEXT:       constant d : ?
-- CHECK-NEXT: t.vhd:162..163: error[DT0400]: value 0 is outside the range 1 to 2147483647 of positive (in instance :top:outer(0):inner(0))
-- CHECK-NEXT: t.vhd:195..204: error[DT0400]: value -1 is outside the range 0 to 2147483647 of natural (in instance :top:outer(2):inner(1))
-- CHECK-NEXT: t.vhd:195..204: error[DT0400]: value -2 is outside the range 0 to 2147483647 of natural (in instance :top:outer(3):inner(1))
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
begin
  outer : for j in 0 to 3 generate
    inner : for i in 0 to 1 generate
      constant c : positive := 0;
      constant d : natural := 2 - i - j;
    begin
    end generate;
  end generate;
end architecture;
