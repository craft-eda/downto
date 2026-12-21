-- A formal associated element by element needs an actual for each of its
-- scalar subelements, also those of a nested record element (LRM 6.5.7.1,
-- 6.5.6.3). GHDL 6.1.0 rejects it; NVC 1.23.1 accepts it.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:400..405: error[DT0367]: element r.b of port o is not associated: every element of a formal associated individually needs an actual (LRM 6.5.7.1, 6.5.6.3)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type pair is record
    a, b : bit;
  end record;
  type nest is record
    r : pair;
    c : bit;
  end record;
end package;
use work.p.all;
entity sub is
  port (o : out nest);
end;
architecture a of sub is
begin
end;
use work.p.all;
entity e is
end;
architecture a of e is
  signal a, c : bit;
begin
  -- o.r.b is left out of the associations of o.
  u1 : entity work.sub port map (o.r.a => a, o.c => c);
end;
