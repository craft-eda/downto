-- Imported subprograms with the same designator are all made directly
-- visible (LRM 12.4 c); choosing between them is overload resolution.
-- RUN: downto bind --candidates --unit work.e e.vhd | FileCheck %s
-- CHECK: 169..170 f -> overloaded(2)
-- CHECK-NEXT: work.p.f@function
-- CHECK-NEXT: work.q.f@function
-- FILE: e.vhd
package p is
  function f return bit;
end package;
package q is
  function f return boolean;
end package;
use work.p.all;
use work.q.all;
entity e is
  port (x : bit := f);
end entity;
