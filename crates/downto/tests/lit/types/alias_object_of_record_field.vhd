-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.pair : record (lo, hi)
-- CHECK-NEXT: implicit "=" [work.p.pair, work.p.pair return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.pair, work.p.pair return std.standard.boolean]
-- CHECK-NEXT: field work.p.pair.lo : std.standard.integer
-- CHECK-NEXT: field work.p.pair.hi : std.standard.integer
-- CHECK-NEXT: constant work.p.z : work.p.pair
-- CHECK-NEXT: alias work.p.first : object std.standard.integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type pair is record lo, hi : integer; end record;
  constant z : pair := (0, 0);
  alias first is z.lo;
end;
