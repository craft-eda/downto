-- A block specification must name a block or generate statement; a signal of
-- the configured architecture does not qualify (LRM 3.4.2).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.c configuration e.vhd
-- CHECK-NEXT: 416..419 top -> work.top@entity
-- CHECK-NEXT: 429..432 rtl -> work.top(rtl)@architecture
-- CHECK-NEXT: 441..442 s -> unresolved
-- CHECK-NOT: error
-- CHECK: e.vhd:441..442: error[DT0206]: no block or generate statement labelled s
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
    for s
    end for;
  end for;
end;
