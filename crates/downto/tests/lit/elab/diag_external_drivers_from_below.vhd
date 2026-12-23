-- The sources of a signal that is not resolved are named as the instance
-- of the signal sees them (LRM 6.4.2.3, 14.7.2): its own processes by
-- label, a process of an instance below it that drives the signal through
-- an external name by the path from it, and any other by its full path.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   c: work.near(a)
-- CHECK-NEXT:     external signal .top.s : bit -> :top:s
-- CHECK-NEXT:     d: work.deep(a)
-- CHECK-NEXT:       external signal .top.s : bit -> :top:s
-- CHECK-NEXT:       far: process
-- CHECK-NEXT:         drives :top:s
-- CHECK-NEXT:     drv: process
-- CHECK-NEXT:       drives :top:s
-- CHECK-NEXT:   own: process
-- CHECK-NEXT:     drives s
-- CHECK-NEXT: t.vhd:394..397: error[DT0458]: signal s is not resolved and has 3 sources: process drv of instance c, process far of instance c:d and process own (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:237..309: note: a source
-- CHECK-NEXT: t.vhd:61..133: note: a source
-- CHECK-NEXT: t.vhd:431..479: note: a source
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity deep is
end entity;
architecture a of deep is
begin
  far : process begin << signal .top.s : bit >> <= '1'; wait; end process;
end architecture;
entity near is
end entity;
architecture a of near is
begin
  d : entity work.deep;
  drv : process begin << signal .top.s : bit >> <= '1'; wait; end process;
end architecture;
entity top is
end entity;
architecture rtl of top is
  signal s : bit;
begin
  c : entity work.near;
  own : process begin s <= '0'; wait; end process;
end architecture;
