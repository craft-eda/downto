-- Two type declarations with the same name are distinct types; each is
-- identified by its declaration.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.t : enumeration (a, b)
-- CHECK-NEXT: implicit "=" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.t, work.p.t return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.t, work.p.t return work.p.t]
-- CHECK-NEXT: implicit maximum [work.p.t, work.p.t return work.p.t]
-- CHECK-NEXT: implicit to_string [work.p.t return std.standard.string]
-- CHECK-NEXT: literal work.p.a : work.p.t
-- CHECK-NEXT: literal work.p.b : work.p.t
-- CHECK-NEXT: work.q package t.vhd
-- CHECK-NEXT: type work.q.t : enumeration (a, b)
-- CHECK-NEXT: implicit "=" [work.q.t, work.q.t return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.q.t, work.q.t return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.q.t, work.q.t return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.q.t, work.q.t return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.q.t, work.q.t return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.q.t, work.q.t return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.q.t, work.q.t return work.q.t]
-- CHECK-NEXT: implicit maximum [work.q.t, work.q.t return work.q.t]
-- CHECK-NEXT: implicit to_string [work.q.t return std.standard.string]
-- CHECK-NEXT: literal work.q.a : work.q.t
-- CHECK-NEXT: literal work.q.b : work.q.t
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type t is (a, b);
end;
package q is
  type t is (a, b);
end;
