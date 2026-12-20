-- A block configuration for an if generate statement selects an alternative
-- by its alternative label (LRM 3.4.2, 11.8).
-- RUN: downto bind --unit work.c e.vhd | FileCheck %s
-- CHECK: work.c configuration e.vhd
-- CHECK-NEXT: 456..459 top -> work.top@entity
-- CHECK-NEXT: 469..472 rtl -> work.top(rtl)@architecture
-- CHECK-NEXT: 481..483 ig -> work.top(rtl).ig@label
-- CHECK-NEXT: 484..490 narrow -> work.top(rtl).ig.narrow@alternative
-- CHECK-NEXT: 502..503 v -> work.top(rtl).ig.narrow.v@label
-- CHECK-NEXT: 506..510 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 522..526 work -> work@library
-- CHECK-NEXT: 527..531 leaf -> work.leaf@entity
-- CHECK-NEXT: 532..533 a -> work.leaf(a)@architecture
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity leaf is
  generic (w : natural := 1);
  port (i : in bit);
end;
architecture a of leaf is
begin
end;
entity top is
  generic (k : natural := 1);
end;
architecture rtl of top is
  component comp is
    generic (w : natural := 1);
    port (i : in bit);
  end component;
  signal s : bit;
begin
  ig : if wide: k > 1 generate
    u : comp port map (s);
  elsif narrow: k = 1 generate
    v : comp port map (s);
  end generate;
end;
configuration c of top is
  for rtl
    for ig(narrow)
      for v : comp use entity work.leaf(a); end for;
    end for;
  end for;
end;
