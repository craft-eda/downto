-- A generic of a subprogram hides a declaration of its name around the
-- subprogram, in the declaration and in the body (LRM 12.1, 12.3), so the type
-- marks of the two denote the same generic wherever that declaration is, and
-- the body completes the declaration (LRM 4.3, 4.10).
-- RUN: downto bind g.vhd | FileCheck %s
-- CHECK: work.e(a) architecture g.vhd
-- CHECK-NOT: error
-- CHECK: work.util package body g.vhd
-- CHECK-NOT: error
-- FILE: g.vhd
package h is
  generic (n : integer);
  type t is (lo, hi);
end package;
package util is
  function pick generic (type t) parameter (c : boolean; a, b : t) return t;
  procedure swap generic (type b) parameter (variable x, y : inout b);
  function width generic (package p is new work.h generic map (<>)) parameter (v : p.t) return integer;
  type t is (idle, busy);
  type counter is protected
    impure function get generic (type t) parameter (x : t) return integer;
    impure function next_one generic (package p is new work.h generic map (<>)) parameter (x : p.t) return integer;
  end protected;
end package;
package body util is
  type b is (yes, no);
  package p is new work.h generic map (n => 3);
  function pick generic (type t) parameter (c : boolean; a, b : t) return t is
  begin
    if c then return a; else return b; end if;
  end function;
  procedure swap generic (type b) parameter (variable x, y : inout b) is
    variable z : b;
  begin
    z := x; x := y; y := z;
  end procedure;
  function width generic (package p is new work.h generic map (<>)) parameter (v : p.t) return integer is
  begin
    return 2;
  end function;
  type counter is protected body
    type t is (red, green);
    package p is new work.h generic map (n => 4);
    impure function get generic (type t) parameter (x : t) return integer is
    begin
      return 3;
    end function;
    impure function next_one generic (package p is new work.h generic map (<>)) parameter (x : p.t) return integer is
    begin
      return 4;
    end function;
  end protected body;
end package body;
entity e is
end entity;
architecture a of e is
  function f generic (type t) parameter (x : t) return integer;
  function g generic (package p is new work.h generic map (<>)) parameter (x : p.t) return integer;
  type t is (five, six);
  package p is new work.h generic map (n => 5);
  function f generic (type t) parameter (x : t) return integer is
  begin
    return 7;
  end function;
  function g generic (package p is new work.h generic map (<>)) parameter (x : p.t) return integer is
  begin
    return 8;
  end function;
  function pick_integer is new work.util.pick generic map (t => integer);
  function f_bit is new f generic map (t => bit);
  constant c1 : integer := pick_integer(true, 1, 2);
  constant c2 : integer := f_bit('1');
begin
end architecture;
