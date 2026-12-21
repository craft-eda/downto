-- The actual of a generic package is an instance of the formal's
-- uninstantiated package (LRM 6.5.7.2); g4 is an instance of g2. Inside
-- wp, q.SIZE is typed through the formal package once. Both reference
-- tools accept it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.g2 package t.vhd
-- CHECK-NEXT: 70..71 W : std.standard.integer
-- CHECK-NEXT: work.u package t.vhd
-- CHECK-NEXT: 271..272 4 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 352..365 pk.DOUBLE + 1 : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 352..361 pk.DOUBLE : std.standard.integer
-- CHECK-NEXT: 364..365 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: work.wp package t.vhd
-- CHECK-NEXT: 187..197 2 * q.SIZE : std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 187..188 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 191..197 q.SIZE : std.standard.integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g2 is
  generic (W : positive);
  constant SIZE : positive := W;
end package;
package wp is
  generic (package q is new work.g2 generic map (<>));
  constant DOUBLE : positive := 2 * q.SIZE;
end package;
package u is
  package g4 is new work.g2 generic map (W => 4);
  package pk is new work.wp generic map (q => g4);
  constant c : integer := pk.DOUBLE + 1;
end package;
