-- A package instance declared in a generic package, whose actual reads a
-- generic of the enclosing package (`nested`) or a constant built from
-- one (`n2`), is seen through each instance of the enclosing package with
-- that package's actual (LRM 4.9, 6.5.6.2): `NZ` and `nested.ZZ` are twice
-- `K`, and `n2.ZZ` twice `K + 1`, in `o5` and in `o7`. Its path holds the
-- enclosing instance (LRM 16.2.5). NVC 1.23.1 stops at elaboration of such
-- a design, and GHDL 6.1.0 fails at run time, so neither gives a value.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.gp package t.vhd
-- CHECK-NEXT:   constant work.gp.zz : deferred (generic)
-- CHECK-NEXT:   constant work.gp.p : deferred (generic)
-- CHECK-NEXT: work.o5 package instance t.vhd
-- CHECK-NEXT: work.o7 package instance t.vhd
-- CHECK-NEXT: work.outer package t.vhd
-- CHECK-NEXT:   constant work.outer.k2 : deferred (generic)
-- CHECK-NEXT:   constant work.outer.nz : deferred (generic)
-- CHECK-NEXT:   constant work.outer.np : deferred (generic)
-- CHECK-NEXT: work.v package t.vhd
-- CHECK-NEXT:   constant work.v.v5 = 10
-- CHECK-NEXT:   constant work.v.w5 = 10
-- CHECK-NEXT:   constant work.v.x5 = 12
-- CHECK-NEXT:   constant work.v.p5 = ":work:o5:nested:" (1 to 16)
-- CHECK-NEXT:   constant work.v.v7 = 14
-- CHECK-NEXT:   constant work.v.w7 = 14
-- CHECK-NEXT:   constant work.v.x7 = 16
-- CHECK-NEXT:   constant work.v.p7 = ":work:o7:n2:" (1 to 12)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (constant Z : integer := 1);
  constant ZZ : integer := Z * 2;
  constant P : string := gp'path_name;
end;
package outer is
  generic (constant K : integer);
  constant K2 : integer := K + 1;
  package nested is new work.gp generic map (Z => K);
  package n2 is new work.gp generic map (Z => K2);
  constant NZ : integer := nested.ZZ;
  constant NP : string := nested.P;
end;
package o5 is new work.outer generic map (K => 5);
package o7 is new work.outer generic map (K => 7);
package v is
  constant v5 : integer := work.o5.NZ;
  constant w5 : integer := work.o5.nested.ZZ;
  constant x5 : integer := work.o5.n2.ZZ;
  constant p5 : string := work.o5.NP;
  constant v7 : integer := work.o7.NZ;
  constant w7 : integer := work.o7.nested.ZZ;
  constant x7 : integer := work.o7.n2.ZZ;
  constant p7 : string := work.o7.n2.P;
end;
