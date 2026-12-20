-- A block configuration for a case generate statement selects an alternative
-- by its alternative label (LRM 3.4.2, 11.8).
-- RUN: downto bind --unit work.c e.vhd | FileCheck %s
-- CHECK: work.c configuration e.vhd
-- CHECK-NEXT: 466..469 top -> work.top@entity
-- CHECK-NEXT: 479..482 rtl -> work.top(rtl)@architecture
-- CHECK-NEXT: 491..493 cg -> work.top(rtl).cg@label
-- CHECK-NEXT: 494..499 other -> work.top(rtl).cg.other@alternative
-- CHECK-NEXT: 511..512 u -> work.top(rtl).cg.other.u@label
-- CHECK-NEXT: 515..519 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 531..535 work -> work@library
-- CHECK-NEXT: 536..540 leaf -> work.leaf@entity
-- CHECK-NEXT: 541..542 a -> work.leaf(a)@architecture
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
  cg : case k generate
    when one: 1 =>
      u : comp port map (s);
    when other: others =>
      u : comp port map (s);
  end generate;
end;
configuration c of top is
  for rtl
    for cg(other)
      for u : comp use entity work.leaf(a); end for;
    end for;
  end for;
end;
