-- In a block, the name of an interface package denotes the instance that the
-- generic map of the block gives it (LRM 6.5.5). So p.s is i.s, and an instance
-- of one is an instance of the other (LRM 6.5.7.2): as the actual of an
-- interface package, in the generic list of the block, where the interface
-- package is named through another one or an alias of it, and for a package
-- inside. A generic map with p.t and p matches one with i.t and i. The same in a
-- block inside, whose p denotes what the p around it does.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     generic v : ?
-- CHECK-NEXT:     generic z : ?
-- CHECK-NEXT:     constant c : integer = 43
-- CHECK-NEXT:     constant d : integer = 43643
-- CHECK-NEXT:     n: block
-- CHECK-NEXT:       generic p : ?
-- CHECK-NEXT:       generic w : ?
-- CHECK-NEXT:       constant c : integer = 43
-- CHECK-NEXT:       constant d : integer = 47
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (n : integer);
  type t is (lo, hi);
  package s is
    generic (m : integer);
    constant c : integer := 10 * n + m;
    package x is
      generic (o : integer);
      constant c : integer := 100 * o + 10 * n + m;
    end package;
  end package;
end package;
package h is
  generic (type e; package q is new work.g generic map (<>));
end package;
package y is
  generic (package zp is new work.g generic map (<>));
  alias za is zp;
end package;
entity top is
end entity;
architecture rtl of top is
  package i is new work.g generic map (n => 4);
  package j is new i.s generic map (m => 3);
  package k is new j.x generic map (o => 6);
  package hi is new work.h generic map (e => i.t, q => i);
  package yi is new work.y generic map (zp => i);
begin
  b : block
    generic (
      package p is new work.g generic map (<>);
      package v is new p.s generic map (<>);
      package z is new work.y generic map (<>));
    generic map (p => i, v => j, z => yi);
    package t is
      generic (package r is new p.s generic map (<>));
      constant c : integer := r.c;
    end package;
    package t2 is
      generic (
        package r1 is new z.zp.s generic map (<>);
        package r2 is new z.za.s generic map (<>);
        package r3 is new v.x generic map (<>);
        package r4 is new work.h generic map (e => p.t, q => p));
      constant c : integer := 1000 * r1.c + r3.c + r2.c - 43;
    end package;
    package u is new t generic map (r => j);
    package u2 is new t2 generic map (r1 => j, r2 => v, r3 => k, r4 => hi);
    constant c : integer := u.c;
    constant d : integer := u2.c;
  begin
    n : block
      generic (
        package p is new work.g generic map (<>);
        package w is new p.s generic map (<>));
      generic map (p => p, w => v);
      package k is new p.s generic map (m => 7);
      package u is new t generic map (r => w);
      package o is new t generic map (r => k);
      constant c : integer := u.c;
      constant d : integer := o.c;
    begin
    end block;
  end block;
end architecture;
