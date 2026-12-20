-- A generic type is an interface type of no class, so a constraint on it
-- is not allowed.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: generic-type work.e.t : generic type
-- CHECK-NEXT: implicit "=" [work.e.t, work.e.t return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.e.t, work.e.t return std.standard.boolean]
-- CHECK-NEXT: port work.e.x : work.e.t range 0 to 1
-- CHECK-NEXT: t.vhd:47..48: error[DT0309]: t is a generic type and takes no constraint
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  generic (type t);
  port (x : in t range 0 to 1);
end;
