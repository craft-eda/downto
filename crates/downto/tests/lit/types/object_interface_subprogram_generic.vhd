-- A generic subprogram has a profile like any subprogram.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: generic-type work.e.t : generic type
-- CHECK-NEXT: implicit "=" [work.e.t, work.e.t return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.e.t, work.e.t return std.standard.boolean]
-- CHECK-NEXT: generic-subprogram work.e.less : [work.e.t, work.e.t return std.standard.boolean]
-- CHECK-NEXT: parameter work.e.less.a : work.e.t
-- CHECK-NEXT: parameter work.e.less.b : work.e.t
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  generic (
    type t;
    function less(a, b : t) return boolean);
end;
