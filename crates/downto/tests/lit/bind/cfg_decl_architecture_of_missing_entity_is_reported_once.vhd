-- A configuration of a missing entity is reported once by the unit index
-- (LRM 3.4.1, 13.5); bind does not cascade into its block configurations.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.c configuration e.vhd
-- CHECK-NEXT: 416..422 nobody -> unresolved
-- CHECK-NEXT: 432..435 rtl -> unresolved
-- CHECK-NEXT: 444..447 blk -> unresolved
-- CHECK-NOT: error
-- CHECK: e.vhd:416..422: error[DT0202]: no design unit work.nobody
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
configuration c of nobody is
  for rtl
    for blk
    end for;
  end for;
end;
