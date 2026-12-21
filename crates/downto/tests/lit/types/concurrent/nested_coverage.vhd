-- Individual associations that cover every scalar subelement of a record
-- port: through a nested record element and through the indexed elements
-- of an array element (LRM 6.5.7.1). NVC 1.23.1 and GHDL 6.1.0 accept it.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type pair is record
    a, b : bit;
  end record;
  type nest is record
    r : pair;
    v : bit_vector(1 downto 0);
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
  signal a, b, c, t0, t1 : bit;
begin
  -- Every scalar subelement of o is associated once: through nested
  -- elements and through the elements of an array element.
  u1 : entity work.sub port map (o.r.a => a, o.r.b => b, o.v(1) => t1, o.v(0) => t0, o.c => c);
end;
