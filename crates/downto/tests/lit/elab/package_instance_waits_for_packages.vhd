-- A library package that reads a package instance is elaborated after it, and
-- the instance after the packages its actuals read (LRM 14.2), however the
-- units are ordered and through a use clause: x = 9 + 1 = 10, k = 10 * 2 =
-- 20. So are the instances declared in a package or its body, and their
-- bodies: m.k = 10 * 3 = 30, i.k = (10 + 1) * 2 = 22 and n.k = 20 + 22 = 42.
-- Only the instances lead to package a.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   constant v1 : natural = 20
-- CHECK-NEXT:   constant v2 : natural = 10
-- CHECK-NEXT:   constant v3 : natural = 20
-- CHECK-NEXT:   constant v4 : natural = 42
-- CHECK-NEXT:   constant v5 : natural = 30
-- CHECK-NEXT:   constant v6 : natural = 22
-- CHECK-NEXT:   constant v7 : natural = 20
-- CHECK-NEXT:   constant v8 : natural = 42
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package d is
  constant x : natural;
end package;
package a is
  constant x : natural;
end package;
package body a is
  constant x : natural := work.d.x + 1;
end package body;
package h is
  generic (w : natural);
  constant k : natural;
  constant l : natural := w;
end package;
package body h is
  constant k : natural := w * 2;
end package body;
package g is
  generic (w : natural);
  constant k : natural;
  package i is new work.h generic map (w => w + 1);
end package;
package body g is
  constant k : natural := w * 2 + i.k;
end package body;
package gi is new work.h generic map (w => work.a.x);
package c1 is
  constant z : natural := work.gi.k;
  constant y : natural := work.gi.l;
end package;
use work.gi.all;
package c2 is
  constant z : natural := k;
end package;
package ho is
  package n is new work.g generic map (w => work.a.x);
  package gg is
    generic (w : natural);
    constant k : natural;
  end package;
  constant y : natural;
end package;
package body ho is
  package body gg is
    constant k : natural := w * 3;
  end package body;
  package m is new gg generic map (w => work.a.x);
  constant y : natural := m.k;
end package body;
package c3 is
  constant z1 : natural := work.ho.n.k;
  constant z2 : natural := work.ho.y;
  constant z3 : natural := work.ho.n.i.k;
end package;
package body d is
  constant x : natural := 9;
end package body;
entity top is
end entity;
architecture a of top is
  constant v1 : natural := work.c1.z;
  constant v2 : natural := work.c1.y;
  constant v3 : natural := work.c2.z;
  constant v4 : natural := work.c3.z1;
  constant v5 : natural := work.c3.z2;
  constant v6 : natural := work.c3.z3;
  constant v7 : natural := work.gi.k;
  constant v8 : natural := work.ho.n.k;
begin
end architecture;
