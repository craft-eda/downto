-- A subprogram body completes only a specification of its own declarative
-- region; a use-imported function of the same name is a different overload,
-- so both are candidates (LRM 4.2, 12.4).
-- RUN: downto bind --candidates e.vhd | FileCheck %s
-- CHECK: 234..235 f -> overloaded(2)
-- CHECK-NEXT:   work.e(a).f@function
-- CHECK-NEXT:   work.p.f@function
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package p is
  function g return bit;
  function f return boolean;
end package;
use work.p.all;
entity e is
end entity;
architecture a of e is
  function f return bit is
  begin
    return '1';
  end function;
  signal t : boolean := f;
begin
end architecture;
