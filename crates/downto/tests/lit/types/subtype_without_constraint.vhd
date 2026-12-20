-- A subtype indication may be just a type mark.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: subtype work.p.whole : std.standard.integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype whole is integer;
end;
