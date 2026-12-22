-- A labelled alternative is the fact alternative PATH LABEL beside the
-- scope of its block (LRM 14.5.3, 16.2.5).
-- RUN: downto elab --format=facts --top work.top t.vhd | FileCheck %s
-- CHECK: alternative :top:first medium
-- CHECK-NEXT: bounds :top:first b -
-- CHECK-NEXT: bounds :top:last e -
-- CHECK-NEXT: generic :top n 2
-- CHECK-NEXT: instance :top top(rtl)
-- CHECK-NEXT: scope :top
-- CHECK-NEXT: scope :top:first
-- CHECK-NEXT: scope :top:last
-- CHECK-NEXT: scope :top:plain
-- CHECK-NEXT: signal :top:first b
-- CHECK-NEXT: signal :top:last e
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
