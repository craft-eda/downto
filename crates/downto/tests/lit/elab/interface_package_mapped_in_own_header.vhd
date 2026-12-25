-- An interface package of a package that maps its own generics denotes the
-- instance its header associates with it (LRM 4.7, 6.5.5): its constants,
-- types, subprograms and generic packages are those of that instance, also
-- through an alias, a use clause, or another interface package of the same
-- header.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic g : integer = 7
-- CHECK-NEXT:   signal x : t
-- CHECK-NEXT:   signal y : s
-- CHECK-NEXT:   constant c1 : integer = 5
-- CHECK-NEXT:   constant c2 : integer = 10
-- CHECK-NEXT:   constant c3 : integer = 5
-- CHECK-NEXT:   constant c4 : integer = 105
-- CHECK-NEXT:   constant c5 : integer = 14
-- CHECK-NEXT:   signal p : t
-- CHECK-NEXT:   signal q : s
-- CHECK-NEXT:   _p0: assignment
-- CHECK-NEXT:     sensitivity y
-- CHECK-NEXT:     drives x
-- CHECK-NEXT:   _p1: assignment
-- CHECK-NEXT:     sensitivity q
-- CHECK-NEXT:     drives p
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (k : integer);
  type t is (lo, hi);
  constant n : integer := k;
  function f (x : integer) return integer;
  package h is generic (z : integer); constant s : integer := z + k; end package;
end package;
package body gp is
  function f (x : integer) return integer is begin return x * k; end function;
end package body;
package i1 is new work.gp generic map (k => 3);
package o is
  generic (w : integer);
  package li is new work.gp generic map (k => w);
  package m is
    generic (package ip is new work.gp generic map (<>); c : ip.t; package iq is new work.gp generic map (<>));
    generic map (ip => li, c => li.hi, iq => ip);
    subtype s is ip.t;
    constant v : integer := ip.n;
    constant v2 : integer := iq.f(2);
    alias a is ip;
    constant v3 : integer := a.n;
    package hh is new ip.h generic map (z => 100);
    constant v4 : integer := hh.s;
  end package;
end package;
package oi is new work.o generic map (w => 5);
entity top is generic (g : integer := 7); end entity;
architecture a of top is
  package gi is new work.gp generic map (k => g);
  package m is
    generic (package ip is new work.gp generic map (<>));
    generic map (ip => gi);
    use ip.all;
    subtype s is t;
    constant v : integer := n + f(1);
  end package;
  signal x : work.oi.li.t;
  signal y : work.oi.m.s;
  constant c1 : integer := work.oi.m.v;
  constant c2 : integer := work.oi.m.v2;
  constant c3 : integer := work.oi.m.v3;
  constant c4 : integer := work.oi.m.v4;
  constant c5 : integer := m.v;
  signal p : gi.t;
  signal q : m.s;
begin
  x <= y;
  p <= q;
end architecture;
