-- The subprogram associated with a generic subprogram is the one its name
-- denotes at the instantiation (LRM 4.9, 6.5.6.2), also where the instance is
-- the actual of a generic package of another instance of the same design
-- entity, in which the names mean other declarations (LRM 6.5.5, 14.3.3.5).
-- The generic v of li is lf of the declaring block, that of lj is l.f and
-- that of l.i is f of l, whose n is 100 + d with the d of the block that
-- declares l: 102 for d = 2 in the outermost, and 101 in the next.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT: m: work.e(a)
-- CHECK: constant c : natural = 7
-- CHECK-NEXT: constant cj : natural = 7
-- CHECK-NEXT: constant cl : natural = 7
-- CHECK: u: work.e(a)
-- CHECK: constant c : natural = 102
-- CHECK-NEXT: constant cj : natural = 102
-- CHECK-NEXT: constant cl : natural = 202
-- CHECK: u: work.e(a)
-- CHECK: constant c : natural = 101
-- CHECK-NEXT: constant cj : natural = 101
-- CHECK-NEXT: constant cl : natural = 201
-- CHECK-NOT: warning
-- CHECK-NOT: error
-- FILE: t.vhd
package t is
  generic (function v return natural);
  function w return natural;
end package;
package body t is
  function w return natural is
  begin
    return v;
  end function;
end package body;
package g is
  generic (n : natural);
  function f return natural;
  package i is new work.t generic map (v => f);
end package;
package body g is
  function f return natural is
  begin
    return n;
  end function;
end package body;
package z is new work.g generic map (n => 7);
entity e is
  generic (
    package p is new work.t generic map (<>);
    package pj is new work.t generic map (<>);
    package pl is new work.t generic map (<>);
    d : natural);
end entity;
architecture a of e is
  function lf return natural is
  begin
    return 200 + d;
  end function;
  package l is new work.g generic map (n => 100 + d);
  package lj is new work.t generic map (v => l.f);
  package li is new work.t generic map (v => lf);
  constant c : natural := p.w;
  constant cj : natural := pj.w;
  constant cl : natural := pl.w;
begin
  r : if d > 0 generate
    u : entity work.e generic map (p => l.i, pj => lj, pl => li, d => d - 1);
  end generate;
end architecture;
entity top is
end entity;
architecture a of top is
begin
  m : entity work.e generic map (p => work.z.i, pj => work.z.i, pl => work.z.i, d => 2);
end architecture;
