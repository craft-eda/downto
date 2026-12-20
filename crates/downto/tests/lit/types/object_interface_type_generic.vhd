-- A generic type is an interface type: only equality and inequality are
-- predefined for it (LRM 6.5.3).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: generic-type work.e.t : generic type
-- CHECK-NEXT: implicit "=" [work.e.t, work.e.t return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.e.t, work.e.t return std.standard.boolean]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  generic (type t);
end;
