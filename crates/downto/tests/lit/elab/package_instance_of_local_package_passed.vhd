-- The code of a generic package declared in an instance or a block reads what
-- is around the package there (LRM 4.9, 12.3), also when an instance of it is
-- the actual of a generic package of another design entity (LRM 6.5.5,
-- 14.3.3.5). With d = 1 in the outermost, l has n = 11, so v(1) of ly is
-- 1 * u + 100 * n + lf(1) with u = 2 and lf(1) = 1 + 5 * d, and the type t of
-- lt is a record of d + 1 bits.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: m: work.e(a)
-- CHECK: constant c : natural = 703
-- CHECK-NEXT: constant s : natural = 1
-- CHECK: u: work.e(a)
-- CHECK: constant c : natural = 1108
-- CHECK-NEXT: constant s : natural = 2
-- CHECK-NOT: warning
-- CHECK-NOT: error
-- FILE: t.vhd
package g is
  generic (n : natural);
  package y is
    generic (u : natural; function f (x : natural) return natural);
    function v (x : natural) return natural;
  end package;
  function same (x : natural) return natural;
  package z is new y generic map (u => 2, f => same);
end package;
package body g is
  function same (x : natural) return natural is
  begin
    return x;
  end function;
  package body y is
    function v (x : natural) return natural is
    begin
      return x * u + 100 * n + f(x);
    end function;
  end package body;
end package body;
package sizes is
  generic (
    type t;
    function make return t;
    function size (x : t) return natural);
  function s return natural;
end package;
package body sizes is
  function s return natural is
    variable x : t := make;
  begin
    return size(x);
  end function;
end package body;
package z is new work.g generic map (n => 7);
package one is
  function make return bit;
  function size (x : bit) return natural;
end package;
package body one is
  function make return bit is
  begin
    return '1';
  end function;
  function size (x : bit) return natural is
  begin
    return 1;
  end function;
end package body;
package zs is new work.sizes generic map (t => bit, make => work.one.make, size => work.one.size);
entity e is
  generic (
    package q is new work.g generic map (<>);
    package p is new q.y generic map (<>);
    package ps is new work.sizes generic map (<>);
    d : natural);
end entity;
architecture a of e is
  type rec is record
    b : bit_vector(d downto 0);
  end record;
  function make return rec is
    variable r : rec;
  begin
    return r;
  end function;
  function size (x : rec) return natural is
  begin
    return x.b'length;
  end function;
  function lf (x : natural) return natural is
  begin
    return x + 5 * d;
  end function;
  package l is new work.g generic map (n => 10 + d);
  package ly is new l.y generic map (u => 2, f => lf);
  package lt is new work.sizes generic map (t => rec, make => make, size => size);
  constant c : natural := p.v(1);
  constant s : natural := ps.s;
begin
  r : if d > 0 generate
    u : entity work.e generic map (q => l, p => ly, ps => lt, d => d - 1);
  end generate;
end architecture;
entity top is
end entity;
architecture a of top is
begin
  m : entity work.e generic map (q => work.z, p => work.z.z, ps => work.zs, d => 1);
end architecture;
