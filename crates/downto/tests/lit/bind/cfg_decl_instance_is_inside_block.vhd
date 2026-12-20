-- An instance inside a block statement is configured within the block
-- configuration of that block, not of the architecture (LRM 3.4.2, 3.4.3).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.c configuration e.vhd
-- CHECK-NEXT: 416..419 top -> work.top@entity
-- CHECK-NEXT: 429..432 rtl -> work.top(rtl)@architecture
-- CHECK-NEXT: 441..442 u -> unresolved
-- CHECK-NEXT: 445..449 comp -> work.top(rtl).comp@component
-- CHECK-NOT: error
-- CHECK: e.vhd:441..442: error[DT0206]: no component instantiation labelled u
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
    for u : comp use open; end for;
  end for;
end;
