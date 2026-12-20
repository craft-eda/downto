-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: type work.e(a).q[1] : incomplete, completed by work.e(a).q[2]
-- CHECK-NEXT: signal work.e(a).s : work.e(a).q[1] (base work.e(a).q[2])
-- CHECK-NEXT: type work.e(a).q[2] : enumeration (x, y)
-- CHECK-NEXT: implicit "=" [work.e(a).q[2], work.e(a).q[2] return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.e(a).q[2], work.e(a).q[2] return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.e(a).q[2], work.e(a).q[2] return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.e(a).q[2], work.e(a).q[2] return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.e(a).q[2], work.e(a).q[2] return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.e(a).q[2], work.e(a).q[2] return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.e(a).q[2], work.e(a).q[2] return work.e(a).q[2]]
-- CHECK-NEXT: implicit maximum [work.e(a).q[2], work.e(a).q[2] return work.e(a).q[2]]
-- CHECK-NEXT: implicit to_string [work.e(a).q[2] return std.standard.string]
-- CHECK-NEXT: literal work.e(a).x : work.e(a).q[2]
-- CHECK-NEXT: literal work.e(a).y : work.e(a).q[2]
-- CHECK-NEXT: work.p package t.vhd
-- CHECK-NEXT: type work.p.t[1] : incomplete, completed by work.p.t[2]
-- CHECK-NEXT: type work.p.t_ptr : access work.p.t[1] (base work.p.t[2])
-- CHECK-NEXT: implicit "=" [work.p.t_ptr, work.p.t_ptr return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.t_ptr, work.p.t_ptr return std.standard.boolean]
-- CHECK-NEXT: implicit deallocate [work.p.t_ptr]
-- CHECK-NEXT: type work.p.t[2] : record (v)
-- CHECK-NEXT: implicit "=" [work.p.t[2], work.p.t[2] return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.t[2], work.p.t[2] return std.standard.boolean]
-- CHECK-NEXT: field work.p.t[2].v : std.standard.integer
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: t.vhd:184..185: error[DT0306]: type q is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type t;
  type t_ptr is access t;
  type t is record v : integer; end record;
end;
package body p is
end;
entity e is end;
architecture a of e is
  type q;
  signal s : q;
  type q is (x, y);
begin
end;
