-- Mutually hiding potentially visible declarations are an error only where
-- the name is used (LRM 12.4); importing both packages alone is legal.
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 110..114 work -> work@library
-- CHECK-NEXT: 115..116 p -> work.p@package
-- CHECK-NEXT: 126..130 work -> work@library
-- CHECK-NEXT: 131..132 q -> work.q@package
-- CHECK-NEXT: 162..165 bit -> std.standard.bit@type
-- CHECK-NEXT: 169..172 '0' -> overloaded(2)
-- FILE: e.vhd
package p is
  constant c : bit := '1';
end package;
package q is
  constant c : bit := '0';
end package;
use work.p.all;
use work.q.all;
entity e is
  port (x : bit := '0');
end entity;
