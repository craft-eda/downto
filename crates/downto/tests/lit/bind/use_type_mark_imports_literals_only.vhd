-- A use clause naming a type also imports its enumeration literals and
-- predefined operations (LRM 12.4) but no other declaration of the package.
-- RUN: not downto bind --unit work.e e.vhd 2>&1 | FileCheck %s
-- CHECK: 96..101 color -> work.p.color@type
-- CHECK: 136..141 green -> work.p.green@literal
-- CHECK: 156..157 k -> unresolved
-- CHECK: e.vhd:156..157: error[DT0206]: k is not declared
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  type color is (red, green);
  constant k : color := red;
end package;
use work.p.color;
entity e is
  port (x : color := green; y : color := k);
end entity;
