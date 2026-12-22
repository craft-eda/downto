-- Declarations seen through instances of generic packages and subprograms
-- (LRM 4.4, 4.9) are evaluated with the generics the generic map gives:
-- an actual, or the default of a formal left unassociated (LRM 6.5.6.2,
-- 6.5.7.2). A generic type denotes its actual subtype, and a generic
-- subprogram with a box default the subprogram of its name visible at the
-- instantiation (`chars` compares characters). A library package instance
-- and a package instance declared in an architecture both evaluate the
-- package body's functions; each subprogram instance has its own generics
-- (`add3`, `add7`). A formal of a subtype that is not fully constrained
-- (`TITLE`) is not static (LRM 9.4.2 c, 9.4.3 c), so constants that read
-- it wait for elaboration (`generic`). A generic map that names a formal by
-- an operator symbol (`rints`) leaves the instance's generics deferred
-- (`typing`). NVC 1.23.1 and GHDL 6.1.0 give the same value for every
-- constant evaluated here.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.chars package instance t.vhd
-- CHECK-NEXT: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT:   constant work.e(a).m1 = 9
-- CHECK-NEXT:   constant work.e(a).a3 = 13
-- CHECK-NEXT:   constant work.e(a).a7 = 17
-- CHECK-NEXT:   constant work.e(a).lt = 2
-- CHECK-NEXT:   constant work.e(a).lc = 3
-- CHECK-NEXT:   constant work.e(a).big : deferred (typing)
-- CHECK-NEXT: work.ints package instance t.vhd
-- CHECK-NEXT: work.sortp package t.vhd
-- CHECK-NEXT:   type work.sortp.element_vector = array (<>)
-- CHECK-NEXT:   constant work.sortp.twice : deferred (generic)
-- CHECK-NEXT:   constant work.sortp.tag : deferred (generic)
-- CHECK-NEXT: work.sortp package body t.vhd
-- CHECK-NEXT: work.user package t.vhd
-- CHECK-NEXT:   constant work.user.s = -2
-- CHECK-NEXT:   constant work.user.c = 11
-- CHECK-NEXT:   constant work.user.t = 10
-- CHECK-NEXT:   constant work.user.l = 8
-- CHECK-NEXT:   constant work.user.m = 'd'
-- CHECK-NEXT:   constant work.user.g : deferred (generic)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package sortp is
  generic (
    type element_t;
    function "<"(a, b : element_t) return boolean is <>;
    constant N : natural := 4;
    constant TITLE : string := "sort");
  type element_vector is array (natural range <>) of element_t;
  constant twice : natural := N * 2;
  constant tag : string := TITLE;
  function smallest(v : element_vector) return element_t;
  function count return natural;
end package;
package body sortp is
  function smallest(v : element_vector) return element_t is
    variable m : element_t := v(v'low);
  begin
    for i in v'range loop
      if v(i) < m then
        m := v(i);
      end if;
    end loop;
    return m;
  end function;
  function count return natural is
  begin
    return twice + 1;
  end function;
end package body;

package ints is new work.sortp generic map (element_t => integer, N => 5);
package chars is new work.sortp generic map (element_t => character);

use work.ints.all;
package user is
  constant s : integer := smallest((7, 3, 9, -2, 5));
  constant c : natural := count;
  constant t : natural := twice;
  constant l : natural := work.chars.twice;
  constant m : character := work.chars.smallest("vhdl");
  constant g : string := work.ints.tag;
end package;

entity e is
end entity;

architecture a of e is
  function maxof
    generic (type t; function better(x, y : t) return boolean)
    parameter (a, b : t) return t is
  begin
    if better(a, b) then
      return a;
    end if;
    return b;
  end function;
  function bigger(x, y : integer) return boolean is
  begin
    return x > y;
  end function;
  function larger is new maxof generic map (t => integer, better => bigger);
  function addn generic (constant k : integer) parameter (x : integer) return integer is
  begin
    return x + k;
  end function;
  function add3 is new addn generic map (k => 3);
  function add7 is new addn generic map (k => 7);
  package local is new work.sortp generic map (element_t => integer, N => 1);
  constant m1 : integer := larger(4, 9);
  constant a3 : integer := add3(10);
  constant a7 : integer := add7(10);
  constant lt : natural := local.twice;
  constant lc : natural := local.count;
  package rints is new work.sortp generic map (element_t => integer, "<" => ">");
  constant big : integer := rints.smallest((7, 3, 9, -2, 5));
begin
end architecture;
