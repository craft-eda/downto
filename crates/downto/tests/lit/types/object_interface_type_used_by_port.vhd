-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: generic-type work.e.t : generic type
-- CHECK-NEXT: implicit "=" [work.e.t, work.e.t return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.e.t, work.e.t return std.standard.boolean]
-- CHECK-NEXT: port work.e.x : work.e.t
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  generic (type t);
  port (x : in t);
end;
