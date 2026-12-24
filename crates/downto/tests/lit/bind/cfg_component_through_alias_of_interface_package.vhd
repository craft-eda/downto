-- An alias of an interface package denotes the actual (LRM 4.9, 6.5.5,
-- 6.6.1), so a component selected through it is the actual's: a
-- configuration specification can name either for the other (LRM 7.3.1),
-- and one for the component of another instance is an error.
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: error[DT0218]: w1 is an instance of component bar, not of component bar
-- CHECK-NOT: error
-- CHECK: error[DT0218]: w2 is an instance of component bar, not of component bar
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
entity top is end entity;
architecture a of top is
  for u1 : work.i1.bar use entity work.oth(x);
  for u2 : work.q1.pa.c use entity work.oth(x);
  for u3 : work.i2.bar use entity work.oth(x);
  for u4 : work.i1.c use entity work.oth(x);
  for w1 : work.i2.bar use entity work.oth(x);
  for w2 : work.r1.pj.bar use entity work.oth(x);
begin
  u1 : work.q1.pa.bar;
  u2 : work.i1.bar;
  u3 : work.r2.m;
  u4 : work.q1.pb.c;
  w1 : work.q1.pa.bar;
  w2 : work.r2.pj.bar;
end architecture;
architecture b of top is
  for all : work.i1.bar use entity work.oth(x);
begin
  u1 : work.q1.pa.bar;
  u2 : work.r1.j.pa.c;
end architecture;
