-- An alias of an interface package denotes, seen through an instance of the
-- package that declares both, the actual (LRM 4.9, 6.5.5, 6.6.1). The
-- constants, types and components read through it are the actual's, so a
-- configuration specification for the component of the actual applies (LRM
-- 7.3.1), with all and with a label, and one for another instance does not:
-- through an alias of the alias, in an instance that a generic package
-- instantiated with different actuals holds, and where the header that
-- declares the interface package holds its generic map (LRM 4.7).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT: signal s1 : bit_vector(1 to 3)
-- CHECK-NEXT: signal s2 : bit_vector(1 to 5)
-- CHECK-NEXT: signal s3 : bit_vector(1 to 3)
-- CHECK-NEXT: signal s4 : bit_vector(1 to 5)
-- CHECK-NEXT: signal t1 : t
-- CHECK-NEXT: signal t2 : t
-- CHECK-NEXT: signal t3 : t
-- CHECK-NEXT: u1: work.oth(x) [component bar]
-- CHECK-NEXT: u2: work.oth(x) [component bar]
-- CHECK-NEXT: u3: work.oth(x) [component bar]
-- CHECK-NEXT: u4: work.oth(x) [component bar]
-- CHECK-NEXT: u5: work.oth(x) [component bar]
-- CHECK-NEXT: u6: work.oth(x) [component bar]
-- CHECK-NEXT: u7: work.oth(x) [component bar]
-- CHECK-NEXT: u8: work.oth(x) [component bar]
-- CHECK-NEXT: w1: work.bar(x) [component bar]
-- CHECK-NEXT: w2: work.bar(x) [component bar]
-- CHECK-NEXT: x1: work.oth(x) [component bar]
-- CHECK-NEXT: x2: work.oth(x) [component bar]
-- CHECK-NEXT: w3: work.bar(x) [component bar]
-- CHECK-NEXT: v1: work.oth(x) [component bar]
-- CHECK-NEXT: v2: work.oth(x) [component bar]
-- CHECK-NOT: error
-- FILE: t.vhd
entity bar is end entity;
architecture x of bar is begin end architecture;
entity oth is end entity;
architecture x of oth is begin end architecture;
package gp is
  generic (k : integer);
  type t is (lo, hi);
  constant n : integer := k;
  component bar is end component;
  alias c is bar;
end package;
package i1 is new work.gp generic map (k => 3);
package i2 is new work.gp generic map (k => 5);
package gq is
  generic (package ip is new work.gp generic map (<>));
  alias pa is ip;
  alias pb is pa;
  alias bc is pb.c;
end package;
package q1 is new work.gq generic map (ip => work.i1);
package q2 is new work.gq generic map (ip => work.i2);
-- The generic package holds instances of the one with the alias.
package gr is
  generic (package op is new work.gp generic map (<>));
  package j is new work.gq generic map (ip => op);
  alias pj is j.pa;
  alias m is pj.bar;
end package;
package r1 is new work.gr generic map (op => work.i1);
package r2 is new work.gr generic map (op => work.i2);
-- The header that declares the interface package holds its generic map.
package mapped is
  generic (package ip is new work.gp generic map (<>));
  generic map (ip => work.i1);
  alias pa is ip;
end package;
package gz is
  generic (package op is new work.gp generic map (<>));
  package m is
    generic (package ip is new work.gp generic map (<>));
    generic map (ip => op);
    alias pa is ip;
  end package;
  alias pm is m.pa;
end package;
package z1 is new work.gz generic map (op => work.i1);
package z2 is new work.gz generic map (op => work.i2);
entity top is end entity;
architecture a of top is
  for all : work.i1.bar use entity work.oth(x);
  for v1 : work.i2.bar use entity work.oth(x);
  for v2 : work.q2.pa.bar use entity work.oth(x);
  signal s1 : bit_vector(1 to work.q1.pa.n);
  signal s2 : bit_vector(1 to work.q2.pb.n);
  signal s3 : bit_vector(1 to work.r1.pj.n);
  signal s4 : bit_vector(1 to work.r2.j.pa.n);
  signal t1 : work.i1.t := work.q1.pa.hi;
  signal t2 : work.q2.pb.t := work.i2.hi;
  signal t3 : work.r1.pj.t := work.q1.pb.hi;
begin
  u1 : work.q1.pa.bar;
  u2 : work.q1.pa.c;
  u3 : work.q1.pb.bar;
  u4 : work.q1.bc;
  u5 : work.r1.j.pa.bar;
  u6 : work.r1.pj.c;
  u7 : work.r1.m;
  u8 : work.mapped.pa.bar;
  w1 : work.q2.pa.bar;
  w2 : work.r2.m;
  x1 : work.z1.m.pa.bar;
  x2 : work.z1.pm.c;
  w3 : work.z2.pm.c;
  v1 : work.q2.pb.c;
  v2 : work.r2.pj.bar;
end architecture;
