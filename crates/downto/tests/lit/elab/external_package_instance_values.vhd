-- The objects of a package instance whose actuals read an external name,
-- or a generate parameter, have the values those actuals give its formals
-- where the instance is elaborated (LRM 8.7, 14.4.2.9): a constant and a
-- subtype of the instance, in a block and in each block of a for generate
-- statement.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     constant z : integer = 6
-- CHECK-NEXT:     signal s : word
-- CHECK-NEXT:     external constant .top.u.c : integer -> :top:u:c
-- CHECK-NEXT:   gen(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:     constant y : integer = 5
-- CHECK-NEXT:     external constant .top.u.c : integer -> :top:u:c
-- CHECK-NEXT:   gen(2): for generate
-- CHECK-NEXT:     constant i : integer = 2
-- CHECK-NEXT:     constant y : integer = 6
-- CHECK-NEXT:     external constant .top.u.c : integer -> :top:u:c
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is
  generic (g : integer := 1);
end entity;
architecture a of cell is
  constant c : integer := g;
begin
end architecture;
package gp is
  generic (n : integer; w : integer := 2);
  constant m : integer := n + w;
  subtype word is bit_vector(n - 1 downto 0);
end package;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  b : block
    package pi is new work.gp generic map (n => << constant .top.u.c : integer >>);
    constant z : integer := pi.m;
    signal s : pi.word;
  begin
  end block;
  gen : for i in 1 to 2 generate
    package pj is new work.gp generic map (n => << constant .top.u.c : integer >>, w => i);
    constant y : integer := pj.m;
  begin
  end generate;
end architecture;
