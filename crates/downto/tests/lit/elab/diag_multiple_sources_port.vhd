-- DT0458 for a port: within the instance of its design entity, the port
-- of mode out or inout is a signal whose sources are those inside, a
-- process of the architecture and an instance below alike (LRM 6.4.2.3),
-- so the error names the port and the instance's path. The instance is
-- then the one source of the actual above.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   signal t : bit
-- CHECK-NEXT:   m: work.mid(a)
-- CHECK-NEXT:     port y : inout bit
-- CHECK-NEXT:     port z : out bit
-- CHECK-NEXT:     inner: work.leaf(a)
-- CHECK-NEXT:       port q : out bit
-- CHECK-NEXT:       _p0: assignment
-- CHECK-NEXT:         drives q
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       drives y
-- CHECK-NEXT:     _p1: assignment
-- CHECK-NEXT:       drives z
-- CHECK-NEXT:     again: assignment
-- CHECK-NEXT:       drives z
-- CHECK-NEXT: t.vhd:143..146: error[DT0458]: port y is not resolved and has 2 sources: port q of instance inner and process _p0 (LRM 6.4.2.3) (in instance :top:m)
-- CHECK-NEXT: t.vhd:247..248: note: a source
-- CHECK-NEXT: t.vhd:253..262: note: a source
-- CHECK-NEXT: t.vhd:156..159: error[DT0458]: port z is not resolved and has 2 sources: process _p1 and process again (LRM 6.4.2.3) (in instance :top:m)
-- CHECK-NEXT: t.vhd:265..274: note: a source
-- CHECK-NEXT: t.vhd:277..294: note: a source
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  port (q : out bit);
end entity;
architecture a of leaf is
begin
  q <= '1';
end architecture;
entity mid is
  port (y : inout bit; z : out bit);
end entity;
architecture a of mid is
begin
  inner : entity work.leaf port map (q => y);
  y <= '0';
  z <= '0';
  again : z <= '1';
end architecture;
entity top is
end entity;
architecture rtl of top is
  signal s, t : bit;
begin
  m : entity work.mid port map (y => s, z => t);
end architecture;
