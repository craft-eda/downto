-- An alias of an enumeration type implicitly aliases its literals, which a
-- use clause of the package makes visible with it (LRM 6.6.3, 12.4).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.c16(a) architecture e.vhd
-- CHECK-NEXT: 182..185 c16 -> work.c16@entity
-- CHECK-NEXT: 202..204 st -> work.q16.st@alias
-- CHECK-NEXT: 208..212 idle -> work.p16.idle@literal
-- CHECK-NEXT: 227..234 boolean -> std.standard.boolean@type
-- CHECK-NEXT: 238..239 s -> work.c16(a).s@signal
-- CHECK-NEXT: 242..246 busy -> work.p16.busy@literal
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package p16 is
  type state_t is (idle, busy);
end package;
package q16 is
  alias st is work.p16.state_t;
end package;
use work.q16.all;
entity c16 is
end entity;
architecture a of c16 is
  signal s : st := idle;
  signal b : boolean := s = busy;
begin
end architecture;
