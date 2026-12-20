-- Unknown options are rejected with status 2.
-- RUN: not --status 2 downto hir --frobnicate e.vhd 2>&1 | FileCheck %s
-- CHECK: downto: unknown option --frobnicate
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
end;
