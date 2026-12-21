-- The actual of a generic package must be an instance of the formal's
-- uninstantiated package (LRM 6.5.7.2); h4 instantiates g3, not g2.
-- NVC and GHDL reject it.
-- RUN: not downto exprs --unit work.u t.vhd 2>&1 | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 324..325 4 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 374..375 4 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 424..426 h4 : error
-- CHECK: t.vhd:424..426: error[DT0350]: h4 is not an instance of the package of generic q (LRM 6.5.7.2)
-- CHECK-NOT: error
-- FILE: t.vhd
package g2 is
  generic (W : positive);
  constant SIZE : positive := W;
end package;
package g3 is
  generic (W : positive);
end package;
package wp is
  generic (package q is new work.g2 generic map (<>));
  constant DOUBLE : positive := 2 * q.SIZE;
end package;
package u is
  package g4 is new work.g2 generic map (W => 4);
  package h4 is new work.g3 generic map (W => 4);
  package pk is new work.wp generic map (q => h4);
  constant c : integer := pk.DOUBLE + 1;
end package;
