-- `use work.all` makes the primary units of the library potentially visible
-- (LRM 12.4), so `p.c` is an expanded name rooted at package p (LRM 8.3).
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 57..61 work -> work@library
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK: 134..135 p -> work.p@package
-- CHECK-NEXT: 136..137 c -> work.p.c@constant
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package p is
  constant c : bit := '1';
end package;
use work.all;
entity e is
end entity;
architecture a of e is
  signal s : bit := p.c;
begin
end architecture;
