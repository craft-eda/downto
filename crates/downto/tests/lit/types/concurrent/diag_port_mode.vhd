-- A port of the enclosing entity as an actual: one of mode in only for a
-- formal of mode in or linkage, and one of mode linkage only for a formal of
-- mode linkage (LRM 6.5.6.3). NVC 1.23.1 and GHDL 6.1.0 reject each
-- instance.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:282..284: error[DT0366]: pi is a port of mode in: it cannot be the actual of port o of mode out (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:359..361: error[DT0366]: pi is a port of mode in: it cannot be the actual of port io of mode inout (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:435..437: error[DT0366]: pi is a port of mode in: it cannot be the actual of port b of mode buffer (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:478..480: error[DT0366]: pl is a port of mode linkage: it cannot be the actual of port i of mode in (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:563..565: error[DT0366]: pl is a port of mode linkage: it cannot be the actual of port io of mode inout (LRM 6.5.6.3)
-- CHECK-NOT: error
-- FILE: t.vhd
entity sub is
  port (i : in bit; o : out bit; io : inout bit; b : buffer bit);
end;
architecture a of sub is
begin
end;

entity top is
  port (pi : in bit; pl : linkage bit);
end;
architecture a of top is
  signal s, t, r : bit;
begin
  u1 : entity work.sub port map (i => s, o => pi, io => t, b => r);
  u2 : entity work.sub port map (i => s, o => t, io => pi, b => r);
  u3 : entity work.sub port map (i => s, o => t, io => r, b => pi);
  u4 : entity work.sub port map (i => pl, o => t, io => r, b => s);
  u5 : entity work.sub port map (i => s, o => t, io => pl, b => r);
end;
