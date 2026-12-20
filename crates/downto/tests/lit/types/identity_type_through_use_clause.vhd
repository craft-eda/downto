-- A type made visible by a use clause is the same type, named by its
-- declaration.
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
-- CHECK-NEXT: constant work.q.c : work.p.t
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type t is (a, b);
end;
use work.p.all;
package q is
  constant c : t := a;
end;
