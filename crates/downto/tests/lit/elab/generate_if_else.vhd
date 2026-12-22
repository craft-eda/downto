-- With another generic value, another alternative is chosen: the final
-- else of the first statement, and none of the second (LRM 14.5.3).
-- RUN: downto elab -g n=7 --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   generic n : natural = 7
-- CHECK-NEXT:   first: if generate, alternative large
-- CHECK-NEXT:   plain: if generate, no block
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
