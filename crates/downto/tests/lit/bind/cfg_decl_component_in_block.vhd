-- The component of a component configuration may be declared in the block
-- statement whose block configuration encloses it (LRM 3.4.3).
-- RUN: downto bind --unit work.c e.vhd | FileCheck %s
-- CHECK: work.c configuration e.vhd
-- CHECK-NEXT: 225..228 top -> work.top@entity
-- CHECK-NEXT: 238..241 rtl -> work.top(rtl)@architecture
-- CHECK-NEXT: 250..253 blk -> work.top(rtl).blk@label
-- CHECK-NEXT: 264..265 u -> work.top(rtl).blk.u@label
-- CHECK-NEXT: 268..273 inner -> work.top(rtl).blk.inner@component
-- CHECK-NEXT: 285..289 work -> work@library
-- CHECK-NEXT: 290..294 leaf -> work.leaf@entity
-- CHECK-NEXT: 295..296 a -> work.leaf(a)@architecture
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity leaf is
end;
architecture a of leaf is
begin
end;
entity top is
end;
architecture rtl of top is
begin
  blk : block
    component inner is
    end component;
  begin
    u : inner;
  end block;
end;
configuration c of top is
  for rtl
    for blk
      for u : inner use entity work.leaf(a); end for;
    end for;
  end for;
end;
