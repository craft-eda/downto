-- A port of mode in left without an actual needs a default; a port of
-- another mode left open needs a fully constrained subtype; a formal
-- associated individually needs every element (LRM 6.5.6.3, 6.5.7.1).
-- NVC 1.23.1 and GHDL 6.1.0 reject the first three instances; GHDL 6.1.0
-- rejects the record with element b missing, which NVC 1.23.1 accepts.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:423..424: error[DT0367]: port i of mode in has no actual, and it has no default (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:473..474: error[DT0367]: port i of mode in is open, and it has no default (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:542..543: error[DT0367]: port o of mode out is open, and its subtype is not fully constrained (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:647..650: error[DT0367]: element b of port r is not associated: every element of a formal associated individually needs an actual (LRM 6.5.7.1, 6.5.6.3)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type pair is record
    a, b : bit;
  end record;
end package;

entity sub is
  port (i : in bit; d : in bit := '0'; o : out bit_vector; k : out bit);
end;
architecture a of sub is
begin
end;

entity rec is
  port (r : in work.p.pair);
end;
architecture a of rec is
begin
end;

entity e is
end;
architecture a of e is
  signal s : bit;
  signal v : bit_vector(0 to 1);
begin
  u1 : entity work.sub port map (o => v, k => s);
  u2 : entity work.sub port map (i => open, o => v, k => s);
  u3 : entity work.sub port map (i => s, o => open, k => s);
  u4 : entity work.sub port map (s, open, v, open);
  u5 : entity work.rec port map (r.a => s);
end;
