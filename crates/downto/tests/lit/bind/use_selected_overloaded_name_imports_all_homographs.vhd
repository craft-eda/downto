-- `use work.p.f` makes every declaration of p named f potentially visible,
-- including all overloads (LRM 12.4).
-- RUN: downto bind --candidates --unit work.e e.vhd | FileCheck %s
-- CHECK: 118..119 f -> overloaded(2)
-- CHECK-NEXT: work.p.f[1]@function
-- CHECK-NEXT: work.p.f[2]@function
-- CHECK: 152..153 f -> overloaded(2)
-- CHECK-NEXT: work.p.f[1]@function
-- CHECK-NEXT: work.p.f[2]@function
-- FILE: e.vhd
package p is
  function f return bit;
  function f return boolean;
  constant g : bit := '0';
end package;
use work.p.f;
entity e is
  port (x : bit := f);
end entity;
