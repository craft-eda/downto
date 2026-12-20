-- A declaration of an uninstantiated package seen through two instances is
-- two declarations (LRM 4.9): use clauses naming both instances make both
-- functions candidates, told apart by the instance.
-- RUN: downto bind --candidates e.vhd | FileCheck %s
-- CHECK: work.c7(a) architecture e.vhd
-- CHECK-NEXT: 373..375 c7 -> work.c7@entity
-- CHECK-NEXT: 395..398 bit -> std.standard.bit@type
-- CHECK-NEXT: 402..403 f -> overloaded(2)
-- CHECK-NEXT: work.ib.f@function
-- CHECK-NEXT: work.ibool.f@function
-- CHECK-NEXT: 404..407 '1' -> overloaded(2)
-- CHECK-NEXT: std.standard.'1'[1]@literal
-- CHECK-NEXT: std.standard.'1'[2]@literal
-- CHECK-NEXT: 426..433 boolean -> std.standard.boolean@type
-- CHECK-NEXT: 437..438 f -> overloaded(2)
-- CHECK-NEXT: work.ib.f@function
-- CHECK-NEXT: work.ibool.f@function
-- CHECK-NEXT: 439..443 true -> std.standard.true@literal
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package gp is
  generic (type t);
  function f (x : t) return t;
end package;
package body gp is
  function f (x : t) return t is
  begin
    return x;
  end function;
end package body;
package ib is new work.gp generic map (t => bit);
package ibool is new work.gp generic map (t => boolean);
use work.ib.all;
use work.ibool.all;
entity c7 is
end entity;
architecture a of c7 is
  constant c1 : bit := f('1');
  constant c2 : boolean := f(true);
begin
end architecture;
