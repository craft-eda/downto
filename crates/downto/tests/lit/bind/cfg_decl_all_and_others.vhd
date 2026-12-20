-- Component configurations accept instantiation lists of labels, others and
-- all (LRM 3.4.3, 7.3.1).
-- RUN: downto bind --unit work.c e.vhd | FileCheck %s
-- CHECK: work.c configuration e.vhd
-- CHECK-NEXT: 402..405 top -> work.top@entity
-- CHECK-NEXT: 415..418 rtl -> work.top(rtl)@architecture
-- CHECK-NEXT: 427..429 u1 -> work.top(rtl).u1@label
-- CHECK-NEXT: 431..433 u2 -> work.top(rtl).u2@label
-- CHECK-NEXT: 436..440 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 452..456 work -> work@library
-- CHECK-NEXT: 457..461 leaf -> work.leaf@entity
-- CHECK-NEXT: 462..463 a -> work.leaf(a)@architecture
-- CHECK-NEXT: 492..496 comp -> work.top(rtl).comp@component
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
  u1 : comp port map (s);
  u2 : comp port map (s);
  u3 : comp port map (s);
end;
configuration c of top is
  for rtl
    for u1, u2 : comp use entity work.leaf(a); end for;
    for others : comp use open; end for;
  end for;
end;
configuration d of top is
  for rtl
    for all : comp use entity work.leaf(a); end for;
  end for;
end;
