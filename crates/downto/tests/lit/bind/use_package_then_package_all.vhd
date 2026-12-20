-- `use work.p` makes the package name p visible, so a later `use p.all`
-- may name it by its simple name (LRM 12.4).
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 57..61 work -> work@library
-- CHECK-NEXT: 62..63 p -> work.p@package
-- CHECK-NEXT: 69..70 p -> work.p@package
-- CHECK: 143..144 c -> work.p.c@constant
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package p is
  constant c : bit := '1';
end package;
use work.p;
use p.all;
entity e is
end entity;
architecture a of e is
  signal s : bit := c;
begin
end architecture;
