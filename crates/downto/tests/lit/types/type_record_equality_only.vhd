-- A record type has equality and inequality and nothing else (LRM 9.2.3).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.point : record (x, y, tag)
-- CHECK-NEXT: implicit "=" [work.p.point, work.p.point return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.point, work.p.point return std.standard.boolean]
-- CHECK-NEXT: field work.p.point.x : std.standard.integer
-- CHECK-NEXT: field work.p.point.y : std.standard.integer
-- CHECK-NEXT: field work.p.point.tag : std.standard.character
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type point is record
    x, y : integer;
    tag  : character;
  end record;
end;
