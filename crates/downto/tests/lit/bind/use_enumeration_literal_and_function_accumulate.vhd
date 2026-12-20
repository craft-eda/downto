-- An enumeration literal and a function with the same designator are both
-- overloadable, so both are made directly visible (LRM 12.4 c).
-- RUN: downto bind --candidates --unit work.e e.vhd | FileCheck %s
-- CHECK: 160..161 z -> overloaded(2)
-- CHECK-NEXT: work.p.z@literal
-- CHECK-NEXT: work.q.z@function
-- FILE: e.vhd
package p is
  type t is (z, o);
end package;
package q is
  function z return bit;
end package;
use work.p.all;
use work.q.all;
entity e is
  port (x : bit := z);
end entity;
