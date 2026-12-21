-- The attributes of a signal parameter that are no implicit signals, such
-- as 'EVENT and 'LAST_VALUE, are read within its subprogram, and the
-- implicit signals of a signal declared outside it are not restricted
-- (LRM 4.2.2.3, 16.2.4). GHDL 6.1.0 accepts it; NVC 1.23.1 rejects
-- g'STABLE, which no clause forbids.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.st entity t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity st is
end entity;
architecture a of st is
  signal g : bit;
  procedure p(signal x : in bit_vector(0 to 1)) is
    variable b : boolean;
    variable v : bit_vector(0 to 1);
  begin
    b := x'event;
    v := x'last_value;
    b := g'stable;
  end procedure;
begin
end architecture;
package gp is
  generic (type t);
  procedure pg(signal s : in t);
end package;
package body gp is
  procedure pg(signal s : in t) is
    variable b : boolean;
    variable v : t;
  begin
    b := s'event;
    v := s'last_value;
  end procedure;
end package body;
