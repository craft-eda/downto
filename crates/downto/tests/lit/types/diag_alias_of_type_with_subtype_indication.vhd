-- A nonobject alias takes no subtype indication (LRM 6.6.1).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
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
-- CHECK-NEXT: alias work.p.u : type work.p.t
-- CHECK-NEXT: brings a b "=" "/=" "<" "<=" ">" ">=" minimum maximum to_string
-- CHECK-NEXT: t.vhd:45..46: error[DT0313]: an alias of a type or subtype takes no subtype indication
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type t is (a, b);
  alias u : t is t;
end;
