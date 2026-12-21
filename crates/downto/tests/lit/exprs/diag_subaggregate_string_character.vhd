-- A string literal in place of a subaggregate has characters of the
-- element type (LRM 9.3.2, 9.3.3.3); both reference tools reject '2'.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 35..41 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 35..36 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 40..41 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 43..49 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 43..44 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 48..49 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 82..94 ("01", "2a") : work.p.grid
-- CHECK-NEXT: 83..87 "01" : work.p.grid subaggregate
-- CHECK-NEXT: 89..93 "2a" : error
-- CHECK-NEXT: t.vhd:89..93: error[DT0318]: '2' is not a literal of bit, the element type of grid
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type grid is array (0 to 1, 0 to 1) of bit;
  constant g : grid := ("01", "2a");
end;
