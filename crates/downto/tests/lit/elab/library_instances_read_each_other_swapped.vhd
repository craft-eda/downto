-- Library package instances whose generic package bodies read each other's
-- declarations: j1 and j3 read j2, and j2 reads both. Each declaration has its
-- value whatever the order of the text, here with the readers first: k1 = 1 * 2 + 2 * 3 = 8,
-- k3 = 6 * 2 + 6 = 18, k2 = 6 + 2 + 18 = 26 (LRM 14.2, 4.9).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT:   constant k1 : natural = 8
-- CHECK-NEXT:   constant k2 : natural = 26
-- CHECK-NEXT:   constant k3 : natural = 18
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
end entity;
architecture t of top is
  constant k1 : natural := work.j1.k;
  constant k2 : natural := work.j2.k;
  constant k3 : natural := work.j3.k;
begin
end architecture;
package j3 is new work.gd generic map (w => work.j2.s);
package j1 is new work.gd generic map (w => 1);
package j2 is new work.ge generic map (w => 2);
package body gd is
  constant k : natural := s + work.j2.s;
end package body;
package ge is
  generic (w : natural);
  constant s : natural := w * 3;
  constant k : natural;
end package;
package body ge is
  constant k : natural := s + work.j1.s + work.j3.k;
end package body;
package gd is
  generic (w : natural);
  constant s : natural := w * 2;
  constant k : natural;
end package;
