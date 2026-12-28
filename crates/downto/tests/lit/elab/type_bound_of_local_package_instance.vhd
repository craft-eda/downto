-- A bound of a type definition reads a constant of a package instance declared
-- beside it. Elaboration gives the declarations their values in turn (LRM
-- 14.4.1), whatever form the generic map has (LRM 6.5.7.1, 6.6.3).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NOT: DT
-- CHECK: constant z : integer = 2
-- CHECK-NEXT: constant c1 : integer = 20
-- CHECK-NEXT: constant c2 : integer = 40
-- CHECK-NEXT: constant c3 : integer = 10
-- CHECK-NEXT: constant c4 : integer = 4
-- FILE: t.vhd
package g is
  generic (n : integer := 7; function "+"(l, r : integer) return integer is <>);
  constant c : integer := 10 * n;
  constant d : integer := n + 1;
end package;
entity top is end entity;
architecture rtl of top is
  alias ag is work.g;
  package i1 is new work.g generic map (n => 1 + 1);
  package i2 is new ag generic map (n => 3 + 1, "+" => "*");
  package i3 is new work.g generic map ("+" => "mod", n => 5 - 4);
  type t1 is range 0 to i1.c;
  type t2 is range 0 to i2.c;
  type t3 is range 0 to i3.c;
  component u is
    generic (a : integer := i1.c + 1; b : integer := i2.c + i3.c);
  end component;
  constant z : integer := 1 + 1;
  constant c1 : integer := t1'pos(t1'high);
  constant c2 : integer := t2'pos(t2'high);
  constant c3 : integer := t3'pos(t3'high);
  constant c4 : integer := i2.d;
begin
end architecture;
