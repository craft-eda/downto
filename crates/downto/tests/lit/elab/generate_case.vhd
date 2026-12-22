-- A case generate statement represents the block of the alternative whose
-- choices give the value of its expression, others standing for the values
-- no other alternative gives (LRM 11.8, 14.5.3). Each value of the domain
-- is given once and no other: the subtype of an object name or a qualified
-- expression, else the type; with others, a choice of a character array
-- gives any value of the length of the others, and without others the
-- choices give every value of a constrained array subtype.
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   generic n : integer range 0 to 3 = 2
-- CHECK-NEXT:   generic mode : string(1 to 3) = "abc" (1 to 3)
-- CHECK-NEXT:   generic pair : bit_vector(1 to 2) = "01" (1 to 2)
-- CHECK-NEXT:   constant st : state = run
-- CHECK-NEXT:   by_range: case generate, alternative low
-- CHECK-NEXT:     signal s : bit
-- CHECK-NEXT:   by_subtype: case generate, alternative 2
-- CHECK-NEXT:     constant c : natural = 3
-- CHECK-NEXT:   by_state: case generate, alternative 2
-- CHECK-NEXT:   by_qualified: case generate, alternative 2
-- CHECK-NEXT:   by_string: case generate, alternative 1
-- CHECK-NEXT:   by_bits: case generate, alternative 2
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
  generic (n : natural range 0 to 3 := 2; mode : string(1 to 3) := "abc";
           pair : bit_vector(1 to 2) := "01");
end entity;
architecture rtl of top is
  type state is (idle, run, stop);
  constant st : state := run;
  subtype small is integer range 0 to 3;
begin
  by_range : case n generate
    when zero : 0 =>
    when low : 1 to 2 =>
      signal s : bit;
    begin
    end low;
    when others =>
  end generate;
  by_subtype : case n generate
    when 0 | 1 =>
    when 2 =>
      constant c : natural := n + 1;
    begin
    end;
    when 3 =>
  end generate;
  by_state : case st generate
    when idle => 
    when run | stop =>
  end generate;
  by_qualified : case small'(n) generate
    when 0 to 1 =>
    when 2 to 3 =>
  end generate;
  by_string : case mode generate
    when "abc" =>
    when "xyz" =>
    when others =>
  end generate;
  by_bits : case pair generate
    when "00" | "11" =>
    when "01" =>
    when "10" =>
  end generate;
end architecture;
