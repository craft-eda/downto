-- A process that drives a port of an instance through an alias of an
-- external name of the port adds a source to the port (LRM 6.4.2.3,
-- 14.7.2), so the port, not resolved, has two sources: the process, named
-- with its instance, and the port of the inner instance that drives it.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   external signal .top.v.m : bit -> :top:v:m
-- CHECK-NEXT:   v: work.mid(a)
-- CHECK-NEXT:     port m : out bit
-- CHECK-NEXT:     u: work.leaf(a)
-- CHECK-NEXT:       port q : out bit
-- CHECK-NEXT:       inner: process
-- CHECK-NEXT:         drives q
-- CHECK-NEXT:   p2: process
-- CHECK-NEXT:     drives :top:v:m
-- CHECK-NEXT: t.vhd:156..159: error[DT0458]: port m is not resolved and has 2 sources: process p2 of instance :top and port q of instance u (LRM 6.4.2.3) (in instance :top:v)
-- CHECK-NEXT: t.vhd:406..454: note: a source
-- CHECK-NEXT: t.vhd:234..235: note: a source
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is port (q : out bit); end; architecture a of leaf is begin inner : process begin q <= '1'; wait; end process; end;
entity mid is port (m : out bit); end; architecture a of mid is begin u : entity work.leaf port map (q => m); end;
entity top is end entity;
architecture rtl of top is
  signal s : bit;
  alias am is << signal .top.v.m : bit >>;
begin
  v : entity work.mid port map (m => s);
  p2 : process begin am <= '0'; wait; end process;
end architecture;
