-- An alias of an interface package denotes the actual (LRM 4.9, 6.5.5,
-- 6.6.1), so the types selected through it are the actual's, also through
-- an alias of the alias, an instance held by an instance, a use clause and
-- as the actual of another instance. Those of different actuals differ
-- (LRM 9.3.2). Inside the package that declares it, the alias and the
-- interface package name the same types, also where the header holds the
-- generic map (LRM 4.7).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: signal work.top(a).s2 : work.i2.t
-- CHECK: signal work.top(a).s3 : work.i1.t
-- CHECK: signal work.top(a).s4 : work.i1.t
-- CHECK-NOT: error
-- CHECK: error[DT0302]: expression of type i1.t where type i2.t is required
-- CHECK-NOT: error
-- CHECK: error[DT0302]: expression of type i2.t where type i1.t is required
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
package open_header is
  generic (package ip is new work.gp generic map (<>));
  alias pa is ip;
  constant a : ip.t := pa.hi;
  constant b : pa.t := ip.lo;
  package again is new work.gq generic map (ip => pa);
  constant d : pa.t := again.pa.hi;
  constant e : ip.t := again.pb.hi;
end package;
package opened is new work.open_header generic map (ip => work.i1);
package mapped is
  generic (package ip is new work.gp generic map (<>));
  generic map (ip => work.i1);
  alias pa is ip;
  constant a : ip.t := pa.hi;
  constant b : pa.t := ip.lo;
  package again is new work.gq generic map (ip => pa);
  constant d : ip.t := again.pa.hi;
end package;
package via is new work.gq generic map (ip => work.q1.pa);
use work.q1.pa.all;
entity top is end entity;
architecture a of top is
  signal s1 : work.i1.t := work.q1.pa.hi;
  signal s2 : work.q2.pb.t := work.i2.hi;
  signal s3 : work.r1.pj.t := work.via.pb.hi;
  signal s4 : t := work.opened.a;
  signal s5 : work.i1.t := work.opened.d;
  signal s6 : integer := work.q1.pa.n + n;
begin
end architecture;
architecture other of top is
  signal s1 : work.i2.t := work.q1.pa.hi;
  signal s2 : work.r1.j.pa.t := work.r2.j.pa.hi;
begin
end architecture;
