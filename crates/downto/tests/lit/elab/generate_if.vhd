-- An if generate statement represents the block of its first condition that
-- is TRUE, a final else being TRUE, or no block (LRM 11.8, 14.5.3). The
-- block's path is the statement's label; an alternative label, or else the
-- alternative's position, is shown after it.
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   generic n : natural = 2
-- CHECK-NEXT:   first: if generate, alternative medium
-- CHECK-NEXT:     signal b : bit
-- CHECK-NEXT:   plain: if generate, alternative 2
-- CHECK-NEXT:     constant c : natural = 20
-- CHECK-NEXT:   absent: if generate, no block
-- CHECK-NEXT:   last: if generate, alternative 2
-- CHECK-NEXT:     signal e : bit
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
  generic (n : natural := 2);
end entity;
architecture rtl of top is
begin
  first : if small : n < 2 generate
    signal a : bit;
  begin
  end small;
  elsif medium : n < 4 generate
    signal b : bit;
  begin
  end medium;
  else large : generate
  end large;
  end generate;
  plain : if n = 1 generate
  elsif n = 2 generate
    constant c : natural := n * 10;
  begin
  end generate;
  absent : if n = 0 generate
    signal z : bit;
  begin
  end generate;
  last : if false generate
  else generate
    signal e : bit;
  begin
  end generate;
end architecture;
