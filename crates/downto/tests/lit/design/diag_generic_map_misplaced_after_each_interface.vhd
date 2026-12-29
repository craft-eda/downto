-- A generic map misplaced after any kind of interface declaration, or in the
-- place of one, leaves the package uninstantiated (LRM 4.7). In t7 the list is
-- not closed, so the generic map is that of the header, and t7 has its
-- constant.
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK-NOT: constant
-- CHECK: constant c of work.top(rtl).t7 : type 0 = 7 at
-- CHECK-NEXT:   not yet emitted: attributes (DS-5)
-- CHECK-NEXT: t.vhd:185..185: error[DT0101]: expected ';' or ')'
-- CHECK-NEXT: t.vhd:345..345: error[DT0101]: expected ';' or ')'
-- CHECK-NEXT: t.vhd:534..534: error[DT0101]: expected ';' or ')'
-- CHECK-NEXT: t.vhd:677..677: error[DT0101]: expected an interface declaration
-- CHECK-NEXT: t.vhd:873..873: error[DT0101]: expected ';' or ')'
-- CHECK-NEXT: t.vhd:968..968: error[DT0101]: expected an interface declaration
-- CHECK-NEXT: t.vhd:1060..1060: error[DT0101]: expected an interface declaration
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (n : integer);
  constant c : integer := n;
end package;
entity top is
end entity;
architecture rtl of top is
  package t1 is
    generic (
      n : integer := 3 generic map (n => 3);
      package r is new work.g generic map (<>));
    constant c : integer := 1;
  end package;
  package t2 is
    generic (
      type t generic map (<>);
      package r is new work.g generic map (<>));
    constant c : integer := 2;
  end package;
  package t3 is
    generic (
      function f (x : integer) return integer generic map (<>);
      package r is new work.g generic map (<>));
    constant c : integer := 3;
  end package;
  package t4 is
    generic (
      generic map (<>);
      package r is new work.g generic map (<>));
    constant c : integer := 4;
  end package;
  package t5 is
    generic (
      package r is new work.g generic map (<>) generic map (<>));
    constant c : integer := 5;
  end package;
  package t6 is
    generic ();
    constant c : integer := 6;
  end package;
  package t7 is
    generic (
      type t;
    generic map (t => integer);
    constant c : integer := 7;
  end package;
begin
end architecture;
