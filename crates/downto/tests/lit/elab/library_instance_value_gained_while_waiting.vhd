-- The declaration of cc waits for the package body it reads the instances i1
-- and i2 through, and has the values they gain meanwhile: i1.k = (2 + 1) * 10 =
-- 30, i2.k = 300 and z = 330 (LRM 4.8, 4.9). The bodies of b and cc need each
-- other's packages, not each other's values.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT:   constant c : natural = 330
-- CHECK-NEXT:   constant d : natural = 2
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (w : natural);
  constant k : natural;
end package;
package body g is
  constant k : natural := w * 10;
end package body;
package a is
  constant x : natural;
end package;
package body a is
  constant x : natural := 2;
end package body;
package i1 is new work.g generic map (w => work.b.y);
package i2 is new work.g generic map (w => work.i1.k);
package cc is
  constant t : natural := work.a.x;
  constant z : natural := work.i1.k + work.i2.k;
end package;
package b is
  constant y : natural := work.a.x + 1;
  constant q : natural;
end package;
package body b is
  constant q : natural := work.cc.t;
end package body;
entity top is end entity;
architecture t of top is
  constant c : natural := work.cc.z;
  constant d : natural := work.b.q;
begin end architecture;
