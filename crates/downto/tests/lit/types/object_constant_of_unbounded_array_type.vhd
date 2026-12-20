-- A constant may take its bounds from its value (LRM 6.4.2.2); its subtype
-- indication is still the unbounded mark.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: constant work.p.msg : std.standard.string
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant msg : string := "hello";
end;
