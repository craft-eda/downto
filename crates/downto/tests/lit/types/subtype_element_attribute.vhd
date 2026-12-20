-- A'ELEMENT denotes the element subtype of an array (LRM 16.2.3).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: subtype work.p.elem : std.standard.character
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype elem is string'element;
end;
