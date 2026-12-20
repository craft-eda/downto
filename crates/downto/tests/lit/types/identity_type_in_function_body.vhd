-- A type declared in a subprogram body belongs to that body.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: function work.p.f : [return std.standard.integer]
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: function work.p(body).f : [return std.standard.integer]
-- CHECK-NEXT: type work.p(body).f.r : integer range 0 to 3
-- CHECK-NEXT: implicit "=" [work.p(body).f.r, work.p(body).f.r return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p(body).f.r, work.p(body).f.r return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p(body).f.r, work.p(body).f.r return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p(body).f.r, work.p(body).f.r return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p(body).f.r, work.p(body).f.r return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p(body).f.r, work.p(body).f.r return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p(body).f.r, work.p(body).f.r return work.p(body).f.r]
-- CHECK-NEXT: implicit maximum [work.p(body).f.r, work.p(body).f.r return work.p(body).f.r]
-- CHECK-NEXT: implicit to_string [work.p(body).f.r return std.standard.string]
-- CHECK-NEXT: implicit "+" [work.p(body).f.r, work.p(body).f.r return work.p(body).f.r]
-- CHECK-NEXT: implicit "-" [work.p(body).f.r, work.p(body).f.r return work.p(body).f.r]
-- CHECK-NEXT: implicit "+" [work.p(body).f.r return work.p(body).f.r]
-- CHECK-NEXT: implicit "-" [work.p(body).f.r return work.p(body).f.r]
-- CHECK-NEXT: implicit "abs" [work.p(body).f.r return work.p(body).f.r]
-- CHECK-NEXT: implicit "*" [work.p(body).f.r, work.p(body).f.r return work.p(body).f.r]
-- CHECK-NEXT: implicit "/" [work.p(body).f.r, work.p(body).f.r return work.p(body).f.r]
-- CHECK-NEXT: implicit "mod" [work.p(body).f.r, work.p(body).f.r return work.p(body).f.r]
-- CHECK-NEXT: implicit "rem" [work.p(body).f.r, work.p(body).f.r return work.p(body).f.r]
-- CHECK-NEXT: implicit "**" [work.p(body).f.r, std.standard.integer return work.p(body).f.r]
-- CHECK-NEXT: variable work.p(body).f.v : work.p(body).f.r
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function f return integer;
end;
package body p is
  function f return integer is
    type r is range 0 to 3;
    variable v : r;
  begin
    return 0;
  end function;
end;
