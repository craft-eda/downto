-- A use clause naming an alias of a type also makes the implicit aliases
-- that follow it visible: the literals of an enumeration type and the units
-- of a physical type (LRM 6.6.3, 12.4).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e(a) architecture e.vhd
-- CHECK-NEXT: 293..294 e -> work.e@entity
-- CHECK-NEXT: 311..313 st -> work.q.st@alias
-- CHECK-NEXT: 317..321 idle -> work.p.idle@literal
-- CHECK-NEXT: 338..340 ln -> work.q.ln@alias
-- CHECK-NEXT: 346..348 mm -> work.p.mm@unit
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package p is
  type state is (idle, busy);
  type len is range 0 to 1000
    units
      um;
      mm = 1000 um;
    end units;
end package;
package q is
  alias st is work.p.state;
  alias ln is work.p.len;
end package;
use work.q.st;
use work.q.ln;
entity e is
end entity;
architecture a of e is
  signal s : st := idle;
  constant l : ln := 3 mm;
begin
end architecture;
