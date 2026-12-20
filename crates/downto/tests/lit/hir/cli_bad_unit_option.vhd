-- --unit takes LIB.NAME.
-- RUN: not --status 2 downto hir --unit e e.vhd 2>&1 | FileCheck %s
-- CHECK: downto: --unit needs LIB.NAME, not e
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
end;
