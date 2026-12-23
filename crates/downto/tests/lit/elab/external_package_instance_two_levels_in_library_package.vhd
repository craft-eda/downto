-- A package instance declared in a library package, of a generic package
-- that instantiates another generic package with its own generic, whose
-- actual reads a constant of a package nested two levels deep in the
-- library package, which reads an external name: the instance and the
-- instance declared in it are elaborated with those values (LRM 14.4.2.9).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r1 : integer = 1104
-- CHECK-NEXT:     constant r2 : integer = 3313
-- CHECK-NEXT:     constant r3 : integer = 2209
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is
  generic (g : integer := 1);
end entity;
architecture a of cell is
  constant c : integer := g;
begin
end architecture;
package gp is
  generic (n : integer);
  constant m : integer := n + 1;
end package;
package gq is
  generic (k : integer);
  package gi is new work.gp generic map (n => k * 2);
  constant mm : integer := gi.m + k;
end package;
package p is
  constant a : integer := << constant .top.u.c : integer >>;
  package inner is
    constant ia : integer := a + 100;
    package inner2 is
      constant ib : integer := ia + 1000;
    end package;
  end package;
  package qi is new work.gq generic map (k => inner.inner2.ib);
end package;
entity reader is
end entity;
architecture a of reader is
  constant r1 : integer := work.p.inner.inner2.ib;
  constant r2 : integer := work.p.qi.mm;
  constant r3 : integer := work.p.qi.gi.m;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
