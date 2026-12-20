-- `use work.p` makes p directly visible, so `p.c` is an expanded name
-- (LRM 8.3, 12.4).
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: 96..97 p -> work.p@package
-- CHECK-NEXT: 98..99 c -> work.p.c@constant
-- FILE: e.vhd
package p is
  constant c : bit := '1';
end package;
use work.p;
entity e is
  port (x : bit := p.c);
end entity;
