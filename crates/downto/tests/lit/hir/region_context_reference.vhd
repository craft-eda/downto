-- A context reference in a unit's context clause.
-- RUN: downto hir e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 0 library lib
-- CHECK-NEXT: 1 context lib.c
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
library lib;
context lib.c;
entity e is
end entity;
