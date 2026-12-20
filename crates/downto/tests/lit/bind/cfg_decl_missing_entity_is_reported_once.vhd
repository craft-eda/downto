-- A missing entity in a component configuration's entity aspect is reported
-- once by the unit index (LRM 13.5); bind does not report the formals it
-- cannot look up.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.c configuration e.vhd
-- CHECK-NEXT: 416..419 top -> work.top@entity
-- CHECK-NEXT: 429..432 rtl -> work.top(rtl)@architecture
-- CHECK-NEXT: 441..444 blk -> work.top(rtl).blk@label
-- CHECK-NEXT: 455..456 u -> work.top(rtl).blk.u@label
-- CHECK-NEXT: 459..463 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 483..487 work -> work@library
-- CHECK-NEXT: 488..493 ghost -> unresolved
-- CHECK-NEXT: 504..505 x -> unresolved
-- CHECK-NEXT: 509..510 s -> work.top(rtl).s@signal
-- CHECK-NOT: error
-- CHECK: e.vhd:488..493: error[DT0202]: no design unit work.ghost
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
        use entity work.ghost port map (x => s);
      end for;
    end for;
  end for;
end;
