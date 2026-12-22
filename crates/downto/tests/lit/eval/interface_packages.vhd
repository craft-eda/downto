-- In an uninstantiated package, a declaration seen through an interface
-- package depends on the package actual, known only in an instance (LRM
-- 6.5.5), so it is deferred there for a generic (`generic`), as one that
-- reads a formal generic constant is. Through an instance, the interface
-- package denotes its actual instance: its generics, its constants and its
-- generic type `T` (LRM 6.5.5, 6.5.3). NVC 1.23.1 gives 4, 6, 5 and
-- 2147483647; GHDL 6.1.0 fails an internal assertion on `use inner.all`
-- for an interface package with a generic type.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.i3 package instance t.vhd
-- CHECK-NEXT: work.inner_g package t.vhd
-- CHECK-NEXT:   constant work.inner_g.x2 : deferred (generic)
-- CHECK-NEXT: work.q3 package instance t.vhd
-- CHECK-NEXT: work.u package t.vhd
-- CHECK-NEXT:   constant work.u.a = 4
-- CHECK-NEXT:   constant work.u.b = 6
-- CHECK-NEXT:   constant work.u.c = 5
-- CHECK-NEXT:   constant work.u.d = 2147483647
-- CHECK-NEXT: work.user_g package t.vhd
-- CHECK-NEXT:   constant work.user_g.y : deferred (generic)
-- CHECK-NEXT:   constant work.user_g.y2 : deferred (generic)
-- CHECK-NEXT:   subtype work.user_g.st : deferred (generic)
-- CHECK-NEXT:   type work.user_g.arr = array (0 to 1)
-- CHECK-NEXT:   constant work.user_g.q : deferred (generic)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package inner_g is
  generic (type T; constant X : integer);
  constant X2 : integer := X * 2;
end;
package user_g is
  generic (package inner is new work.inner_g generic map (<>));
  use inner.all;
  constant Y : integer := X + 1;
  constant Y2 : integer := inner.X2;
  subtype ST is T;
  type arr is array (0 to 1) of inner.T;
  constant Q : integer := arr'length + X;
end;
package i3 is new work.inner_g generic map (T => integer, X => 3);
package q3 is new work.user_g generic map (inner => work.i3);
package u is
  constant a : integer := work.q3.Y;
  constant b : integer := work.q3.Y2;
  constant c : integer := work.q3.Q;
  constant d : integer := work.q3.ST'high;
end;
