-- Instances nest three levels deep: `g3` declares two instances of `g2`,
-- and `g2` an instance of `g1`. Each name through the nested instances,
-- written in `g3` (`C2`, `C3`) or outside it (`x3`), is seen through the
-- library instance of `g3` that the code belongs to (LRM 4.9): `C2` is
-- 3 * (K + 1) + 3 * (2 * K + 1), 51 in `t1` and 96 in `t2`. Paths hold every
-- level (LRM 16.2.5).
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.g1 package t.vhd
-- CHECK-NEXT:   constant work.g1.a : deferred (generic)
-- CHECK-NEXT:   constant work.g1.p : deferred (generic)
-- CHECK-NEXT: work.g2 package t.vhd
-- CHECK-NEXT:   constant work.g2.c1 : deferred (generic)
-- CHECK-NEXT: work.g3 package t.vhd
-- CHECK-NEXT:   constant work.g3.c2 : deferred (generic)
-- CHECK-NEXT:   constant work.g3.c3 : deferred (generic)
-- CHECK-NEXT: work.t1 package instance t.vhd
-- CHECK-NEXT: work.t2 package instance t.vhd
-- CHECK-NEXT: work.u package t.vhd
-- CHECK-NEXT:   constant work.u.x1 = 51
-- CHECK-NEXT:   constant work.u.x2 = 66
-- CHECK-NEXT:   constant work.u.x3 = 63
-- CHECK-NEXT:   constant work.u.x4 = 96
-- CHECK-NEXT:   constant work.u.x5 = 23
-- CHECK-NEXT:   constant work.u.p1 = ":work:t2:l2b:l1:" (1 to 16)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g1 is
  generic (constant A0 : integer);
  constant A : integer := A0 * 3;
  constant P : string := g1'path_name;
end;
package g2 is
  generic (constant B : integer);
  package l1 is new work.g1 generic map (A0 => B + 1);
  constant C1 : integer := l1.A + B;
end;
package g3 is
  generic (constant K : integer);
  package l2a is new work.g2 generic map (B => K);
  package l2b is new work.g2 generic map (B => K * 2);
  constant C2 : integer := l2a.l1.A + l2b.l1.A;
  constant C3 : integer := l2a.C1 + l2b.C1;
end;
package t1 is new work.g3 generic map (K => 5);
package t2 is new work.g3 generic map (K => 10);
package u is
  constant x1 : integer := work.t1.C2;
  constant x2 : integer := work.t1.C3;
  constant x3 : integer := work.t2.l2b.l1.A;
  constant x4 : integer := work.t2.C2;
  constant x5 : integer := work.t1.l2a.C1;
  constant p1 : string := work.t2.l2b.l1.P;
end;
