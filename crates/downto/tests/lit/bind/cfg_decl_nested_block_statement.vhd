-- Nested block configurations name block statement labels, resolved within
-- the block configured by the enclosing block configuration (LRM 3.4.2).
-- RUN: downto bind --unit work.c e.vhd | FileCheck %s
-- CHECK: work.c configuration e.vhd
-- CHECK-NEXT: 403..406 top -> work.top@entity
-- CHECK-NEXT: 416..419 rtl -> work.top(rtl)@architecture
-- CHECK-NEXT: 428..433 outer -> work.top(rtl).outer@label
-- CHECK-NEXT: 444..449 inner -> work.top(rtl).outer.inner@label
-- CHECK-NEXT: 462..463 u -> work.top(rtl).outer.inner.u@label
-- CHECK-NEXT: 466..470 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 482..486 work -> work@library
-- CHECK-NEXT: 487..491 leaf -> work.leaf@entity
-- CHECK-NEXT: 492..493 a -> work.leaf(a)@architecture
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
end;
architecture rtl of top is
  component comp is
    generic (w : natural := 1);
    port (i : in bit);
  end component;
  signal s : bit;
begin
  outer : block
  begin
    inner : block
    begin
      u : comp port map (s);
    end block;
  end block;
end;
configuration c of top is
  for rtl
    for outer
      for inner
        for u : comp use entity work.leaf(a); end for;
      end for;
    end for;
  end for;
end;
