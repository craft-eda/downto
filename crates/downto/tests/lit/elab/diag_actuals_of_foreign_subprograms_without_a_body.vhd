-- The actuals of a call of a foreign subprogram are associated with its
-- parameters as those of any other, whether or not it has a body (LRM 4.3,
-- 14.6 b): each is evaluated, and its value shall belong to the subtype of the
-- parameter, as shall that of a default (LRM 9.3.4, 5.3.2.2). So it is for an
-- operator, a method, a subprogram of a package instance and a call that a
-- called function makes. What the call gives is not known.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: constant good1 : ?
-- CHECK: constant bad8 : ?
-- CHECK-NEXT: t.vhd:1381..1383: error[DT0400]: value -1 is outside the range 0 to 2147483647 of natural
-- CHECK-NEXT: t.vhd:1417..1422: error[DT0402]: division by zero
-- CHECK-NEXT: t.vhd:1454..1465: error[DT0400]: value -1 is outside the range 0 to 2147483647 of natural
-- CHECK-NEXT: t.vhd:1501..1512: error[DT0401]: value of length 3 does not match the length 2 of pair
-- CHECK-NEXT: t.vhd:1541..1552: error[DT0401]: value of length 3 does not match the length 2 of pair
-- CHECK-NEXT: t.vhd:1599..1600: error[DT0400]: value 4 is outside the range 0 to 3 of integer
-- CHECK-NEXT: t.vhd:1632..1641: error[DT0400]: value -2 is outside the range 0 to 2147483647 of natural, in the call of called
-- CHECK-NEXT: t.vhd:975..980: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:1672..1681: error[DT0400]: value -3 is outside the range 0 to 2147483647 of natural, in the call of called
-- CHECK-NEXT: t.vhd:1050..1052: note: evaluation stopped here
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type pair is array (0 to 1) of bit;
  function f (x : natural) return natural;
  function d (x : natural := -1; y : pair) return natural;
  function "+" (l, r : pair) return pair;
  attribute foreign of f : function is "lib f";
  attribute foreign of d : function is "lib d";
  attribute foreign of "+" : function is "lib plus";
  type prot is protected
    impure function m (x : natural) return natural;
    attribute foreign of m : function is "lib m";
  end protected;
end package;
package body p is
  type prot is protected body
  end protected body;
end package body;
package g is
  generic (n : integer);
  function f (x : integer range 0 to n) return natural;
  attribute foreign of f : function is "lib g";
end package;
use work.p.all;
entity top is
end entity;
architecture rtl of top is
  package i is new work.g generic map (n => 3);
  function called (i : integer) return natural is
    variable v : prot;
  begin
    if i = 0 then
      return f(i - 2);
    elsif i = 1 then
      return f(i);
    end if;
    return v.m(-3);
  end function;
  constant three : bit_vector(0 to 2) := "010";
  constant two : pair := "01";
  constant good1 : natural := f(1);
  constant good2 : natural := d(1, two);
  constant good3 : pair := two + two + two;
  constant good4 : natural := i.f(3);
  constant good5 : natural := called(1);
  constant bad1 : natural := f(-1);
  constant bad2 : natural := f(1 / 0);
  constant bad3 : natural := d(y => two);
  constant bad4 : natural := d(1, pair(three));
  constant bad5 : pair := pair(three) + two + two;
  constant bad6 : natural := i.f(4);
  constant bad7 : natural := called(0);
  constant bad8 : natural := called(2);
begin
end architecture;
