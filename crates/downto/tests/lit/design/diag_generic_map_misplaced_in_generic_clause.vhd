-- A package with a syntax error in its generic clause still has that clause,
-- so it is uninstantiated and has no constants of its own (LRM 4.7): a generic
-- map in an open list is not that of the header.
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK-NEXT:   entity t.vhd:
-- CHECK-NEXT:   architecture t.vhd:
-- CHECK-NEXT:   not yet emitted: attributes (DS-5)
-- CHECK-NEXT: t.vhd:209..209: error[DT0101]: expected ')'
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (n : integer);
  constant c : integer := n;
end package;
entity top is
end entity;
architecture rtl of top is
  package t2 is
    generic (
      package r1 is new work.g generic map (<>generic map (<>);
      package r2 is new work.g generic map (<>));
    constant c : integer := r2.c;
  end package;
begin
end architecture;
