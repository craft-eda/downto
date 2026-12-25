-- A package instance whose generic map names the instance itself, through an
-- alias of its interface package or of a component in it, depends on itself
-- (LRM 13.5). Its interface package has no actual, and what is read through
-- the instance is not reported again. By its simple name the instance is
-- visible in its own generic map, but its declarations are not: they stand in
-- the uninstantiated package (LRM 4.9, 12.3).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: error[DT0211]: design unit work.q depends on itself
-- CHECK-NOT: error
-- CHECK: error[DT0211]: design unit work.r depends on itself
-- CHECK-NOT: error
-- CHECK: error[DT0214]: pa is not declared in package instance work.s
-- CHECK-NOT: error
-- CHECK: error[DT0214]: n is not declared in package instance work.v
-- CHECK-NOT: error
-- CHECK: error[DT0214]: k is not declared in package instance work.v
-- CHECK-NOT: error
-- CHECK: error[DT0214]: t is not declared in package instance work.v
-- CHECK-NOT: error
-- CHECK: error[DT0214]: lo is not declared in package instance work.v
-- CHECK-NOT: error
-- FILE: t.vhd
package gp is
  generic (k : integer);
  type t is (lo, hi);
  constant n : integer := k;
  component c is end component;
end package;
package gq is
  generic (package ip is new work.gp generic map (<>));
  alias pa is ip;
  alias a is ip.c;
end package;
package q is new work.gq generic map (ip => work.q.pa);
package r is new work.gq generic map (ip => work.r.a);
package s is new work.gq generic map (ip => s.pa);
package v is new work.gp generic map (k => v.n + v.k + v.t'pos(v.lo));
entity top is end entity;
architecture a of top is
  constant k : integer := work.q.pa.n;
  signal s : work.q.pa.t := work.q.pa.hi;
  signal b : bit_vector(1 to work.r.pa.n + work.s.pa.n + work.v.n);
  for all : work.q.a use open;
begin
  u1 : work.q.pa.c;
  u2 : work.q.a;
  u3 : work.r.a;
  u4 : work.s.pa.c;
  u5 : work.s.a;
end architecture;
