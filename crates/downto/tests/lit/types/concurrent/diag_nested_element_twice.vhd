-- An element of a nested record port is associated once: a whole element
-- after one of its own elements associates that one twice (LRM 6.5.7.1).
-- NVC 1.23.1 accepts the first instance and GHDL 6.1.0 stops with an
-- assertion failure on it; both accept the second.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:383..386: error[DT0369]: port n is associated more than once (LRM 6.5.7.3)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type pair is record
    a, b : bit;
  end record;
  type nest is record
    x : pair;
    y : bit;
  end record;
end package;

use work.p.all;
entity sub is
  port (n : in nest);
end;
architecture a of sub is
begin
end;

use work.p.all;
entity e is
end;
architecture a of e is
  signal s, t : bit;
  signal q : pair;
begin
  u1 : entity work.sub port map (n.x.a => s, n.x => q, n.y => t);
  u2 : entity work.sub port map (n.x.a => s, n.x.b => t, n.y => t);
end;
