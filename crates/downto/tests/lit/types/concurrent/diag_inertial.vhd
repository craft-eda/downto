-- The reserved word inertial stands only in a port map, and only before
-- the actual of a port of mode in (LRM 6.5.7.1, 6.5.6.3). NVC 1.23.1
-- accepts the first instance and rejects the other two; GHDL 6.1.0 does
-- not parse inertial in an association.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:307..308: error[DT0365]: port o is of mode out: only a port of mode in can be associated with an expression, inertial or not (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:361..362: error[DT0368]: inertial may appear only in a port map (LRM 6.5.7.1)
-- CHECK-NOT: error
-- FILE: t.vhd
entity sub is
  generic (n : integer := 0);
  port (i : in bit; o : out bit);
end;
architecture a of sub is
begin
end;

entity e is
end;
architecture a of e is
  signal s, t : bit;
begin
  u1 : entity work.sub port map (i => inertial s and t, o => t);
  u2 : entity work.sub port map (i => s, o => inertial t);
  u3 : entity work.sub generic map (n => inertial 1) port map (i => s, o => t);
end;
