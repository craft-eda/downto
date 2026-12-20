-- WORK denotes the library into which the unit is analysed (LRM 13.2), here
-- util, so `work.p` is util.p.
-- RUN: downto bind --unit util.q util=p.vhd | FileCheck %s
-- CHECK: util.q package p.vhd
-- CHECK-NEXT: 72..76 work -> util@library
-- CHECK-NEXT: 77..78 p -> util.p@package
-- CHECK: 106..107 c -> util.p.c@constant
-- FILE: p.vhd
package p is
  constant c : bit := '1';
end package;
package q is
  use work.p.all;
  constant d : bit := c;
end package;
