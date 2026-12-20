-- The alternative labels within one if or case generate statement shall all
-- be distinct (LRM 11.8). GHDL agrees; NVC 1.23.1 accepts them. Equal
-- labels in different generate statements are fine.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:123..126: error[DT0216]: alternative label one is already used in this generate statement
-- CHECK-NEXT: e.vhd:95..98: note: first used here
-- CHECK-NEXT: e.vhd:231..233: error[DT0216]: alternative label c1 is already used in this generate statement
-- CHECK-NEXT: e.vhd:212..214: note: first used here
-- CHECK-NOT: error
-- FILE: e.vhd
entity al is
  generic (w : natural := 1);
end entity;
architecture a of al is
begin
  g1 : if one: w = 1 generate
  elsif one: w = 2 generate
  else two: generate
  end generate;
  g2 : case w generate
    when c1: 0 => 
    when c1: others =>
  end generate;
  g3 : if x: w = 1 generate
  end generate;
  g4 : if x: w = 1 generate
  end generate;
end architecture;
