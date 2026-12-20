-- A discrete range of an index constraint may be a subtype name.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: subtype work.p.idx : std.standard.natural range 0 to 7 (base std.standard.integer)
-- CHECK-NEXT: subtype work.p.octet : std.standard.bit_vector(idx)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype idx is natural range 0 to 7;
  subtype octet is bit_vector(idx);
end;
