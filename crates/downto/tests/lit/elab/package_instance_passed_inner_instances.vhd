-- What belongs to a package instance passed to another design entity:
-- an instance declared in it, whose generic subprogram is a function of the
-- passed instance that calls the actual of another generic subprogram
-- (LRM 6.5.6.2), and an instance in the actual of its own generic package
-- (LRM 6.5.5, 14.3.3.5). The function lf is that of the block that declares
-- the instances.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: u: work.leaf(a)
-- CHECK: constant c1 : integer = 23
-- CHECK: constant c2 : integer = 12
-- CHECK: constant c3 : integer = 16
-- CHECK: constant c4 : integer = 12
-- CHECK: constant c5 : integer = 12
-- CHECK: constant c6 : integer = 23
-- CHECK: constant c7 : integer = 12
-- CHECK-NOT: DT0
-- FILE: t.vhd
package t is
  generic (n : integer; function v (x : integer) return integer);
  constant tc : integer := n * 3;
  function w (x : integer) return integer;
end package;
package body t is
  function w (x : integer) return integer is
  begin
    return v(x) + 1;
  end function;
end package body;
package h is
  generic (k : integer; function fn (x : integer) return integer);
  function twice (x : integer) return integer;
  package j is new work.t generic map (n => k, v => twice);
  package jf is new work.t generic map (n => k, v => fn);
  package jj is
    generic (function r (x : integer) return integer);
    package jt is new work.t generic map (n => k, v => r);
  end package;
  package ji is new jj generic map (r => fn);
end package;
package body h is
  function twice (x : integer) return integer is
  begin
    return fn(x) * 2;
  end function;
end package body;
package o is
  generic (package p is new work.h generic map (<>));
end package;
entity leaf is
  generic (
    package p is new work.h generic map (<>);
    package q is new work.o generic map (<>));
end entity;
architecture a of leaf is
  function lf (x : integer) return integer is
  begin
    return 1000;
  end function;
  constant c1 : integer := p.j.w(1);
  constant c2 : integer := q.p.j.tc;
  constant c3 : integer := q.p.k + p.j.tc / 2;
  constant c4 : integer := p.jf.w(1);
  constant c5 : integer := p.ji.jt.w(1);
  constant c6 : integer := q.p.j.w(1);
  constant c7 : integer := q.p.ji.jt.w(1);
begin
end architecture;
entity top is
end entity;
architecture a of top is
  constant d : integer := 10;
  function lf (x : integer) return integer is
  begin
    return x + d;
  end function;
  package l is new work.h generic map (k => 8, fn => lf);
  package lh is new work.h generic map (k => 4, fn => lf);
  package lo is new work.o generic map (p => lh);
begin
  u : entity work.leaf generic map (p => l, q => lo);
end architecture;
