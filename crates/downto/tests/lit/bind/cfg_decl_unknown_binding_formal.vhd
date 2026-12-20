-- A named formal in a component configuration's binding indication must be a
-- generic or port of the bound entity (LRM 7.3.2.2).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.c configuration e.vhd
-- CHECK-NEXT: 416..419 top -> work.top@entity
-- CHECK-NEXT: 429..432 rtl -> work.top(rtl)@architecture
-- CHECK-NEXT: 441..444 blk -> work.top(rtl).blk@label
-- CHECK-NEXT: 455..456 u -> work.top(rtl).blk.u@label
-- CHECK-NEXT: 459..463 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 483..487 work -> work@library
-- CHECK-NEXT: 488..492 leaf -> work.leaf@entity
-- CHECK-NEXT: 493..494 a -> work.leaf(a)@architecture
-- CHECK-NEXT: 509..514 width -> unresolved
-- CHECK-NOT: error
-- CHECK: e.vhd:509..514: error[DT0219]: width is not a formal of entity work.leaf
-- CHECK-NOT: error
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
    port (i : in bit);
  end component;
  signal s : bit;
begin
  blk : block
  begin
    u : comp port map (s);
  end block;
  g : for j in 0 to 3 generate
  end generate;
  ig : if yes: true generate
  end generate;
end;
configuration c of top is
  for rtl
    for blk
      for u : comp
        use entity work.leaf(a) generic map (width => 2);
      end for;
    end for;
  end for;
end;
