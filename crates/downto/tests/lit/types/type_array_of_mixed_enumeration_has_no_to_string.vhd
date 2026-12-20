-- An enumeration with an identifier literal disqualifies its arrays from
-- TO_STRING (LRM 5.7).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.tri : enumeration ('0', '1', z)
-- CHECK-NEXT: implicit "=" [work.p.tri, work.p.tri return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.tri, work.p.tri return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.tri, work.p.tri return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.tri, work.p.tri return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.tri, work.p.tri return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.tri, work.p.tri return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.tri, work.p.tri return work.p.tri]
-- CHECK-NEXT: implicit maximum [work.p.tri, work.p.tri return work.p.tri]
-- CHECK-NEXT: implicit to_string [work.p.tri return std.standard.string]
-- CHECK-NEXT: literal work.p.'0' : work.p.tri
-- CHECK-NEXT: literal work.p.'1' : work.p.tri
-- CHECK-NEXT: literal work.p.z : work.p.tri
-- CHECK-NEXT: type work.p.tris : array (std.standard.natural (base std.standard.integer) range <>) of work.p.tri
-- CHECK-NEXT: implicit "=" [work.p.tris, work.p.tris return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.tris, work.p.tris return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.tris, work.p.tris return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.tris, work.p.tris return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.tris, work.p.tris return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.tris, work.p.tris return std.standard.boolean]
-- CHECK-NEXT: implicit "&" [work.p.tris, work.p.tris return work.p.tris]
-- CHECK-NEXT: implicit "&" [work.p.tris, work.p.tri return work.p.tris]
-- CHECK-NEXT: implicit "&" [work.p.tri, work.p.tris return work.p.tris]
-- CHECK-NEXT: implicit "&" [work.p.tri, work.p.tri return work.p.tris]
-- CHECK-NEXT: implicit minimum [work.p.tris, work.p.tris return work.p.tris]
-- CHECK-NEXT: implicit maximum [work.p.tris, work.p.tris return work.p.tris]
-- CHECK-NEXT: implicit minimum [work.p.tris return work.p.tri]
-- CHECK-NEXT: implicit maximum [work.p.tris return work.p.tri]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type tri is ('0', '1', z);
  type tris is array (natural range <>) of tri;
end;
