-- What packages that depend on each other declare through one another is
-- unknown because of that error, whichever of them a port names, and so are
-- the values of a package instance one of them declares. Another error in
-- such a package is the cause of what depends on it alone, and one that is
-- not on the way explains nothing, also where it comes first (DS-12, LRM 13.5).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unknown 0: the subtype of port x: error, DT0211 at t.vhd:[[AT:[0-9.]+]]: circular dependency
-- CHECK-NEXT: unknown 1: the subtype of port y: error, DT0211 at t.vhd:[[AT]]: circular dependency
-- CHECK-NEXT: unknown 2: the subtype of port v: error, DT0211 at t.vhd:[[AT]]: circular dependency
-- CHECK-NEXT: unknown 3: the subtype of port w: error, DT0402 at
-- CHECK-NOT: DT0600
-- FILE: t.vhd
package g is
  generic (n : natural);
  subtype v is bit_vector(n downto 0);
end package;
package a is
  constant aside : bit := 5;
  package i is new work.g generic map (n => 3);
  subtype t is work.b.t;
end package;
package b is
  subtype t is work.a.t;
  constant k : natural := 1 / 0;
end package;
entity top is
  port (
    x : in work.a.t;
    y : in work.b.t;
    v : in work.a.i.v;
    w : in bit_vector(work.b.k downto 0));
end entity;
architecture rtl of top is
begin
end architecture;
