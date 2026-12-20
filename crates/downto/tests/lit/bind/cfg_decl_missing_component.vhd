-- The component name of a component configuration must denote a visible
-- component declaration (LRM 3.4.3).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.c configuration e.vhd
-- CHECK-NEXT: 416..419 top -> work.top@entity
-- CHECK-NEXT: 429..432 rtl -> work.top(rtl)@architecture
-- CHECK-NEXT: 441..444 blk -> work.top(rtl).blk@label
-- CHECK-NEXT: 455..456 u -> work.top(rtl).blk.u@label
-- CHECK-NEXT: 459..465 nocomp -> unresolved
-- CHECK-NOT: error
-- CHECK: e.vhd:459..465: error[DT0217]: no component nocomp is visible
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
      for u : nocomp use open; end for;
    end for;
  end for;
end;
