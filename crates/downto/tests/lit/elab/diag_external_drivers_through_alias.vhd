-- A process that drives a signal through an external name that denotes an
-- alias of the signal drives the signal itself (LRM 6.6.2, 14.7.2), a
-- source of it with the port actual and the process that drives it by its
-- name; not resolved, it is reported with its three sources (LRM 6.4.2.3).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   external signal .top.as1 : bit -> :top:as1
-- CHECK-NEXT:   u: work.leaf(a)
-- CHECK-NEXT:     port q : out bit
-- CHECK-NEXT:   p1: process
-- CHECK-NEXT:     drives s
-- CHECK-NEXT:   p2: process
-- CHECK-NEXT:     drives :top:as1
-- CHECK-NEXT: t.vhd:143..146: error[DT0458]: signal s is not resolved and has 3 sources: process p2 of instance :top, port q of instance u and process p1 (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:266..339: note: a source
-- CHECK-NEXT: t.vhd:210..211: note: a source
-- CHECK-NEXT: t.vhd:216..263: note: a source
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is port (q : out bit); end; architecture a of leaf is begin end;
entity top is end entity;
architecture rtl of top is
  signal s : bit;
  alias as1 is s;
begin
  u : entity work.leaf port map (q => s);
  p1 : process begin s <= '1'; wait; end process;
  p2 : process begin << signal .top.as1 : bit >> <= '0'; wait; end process;
end architecture;
