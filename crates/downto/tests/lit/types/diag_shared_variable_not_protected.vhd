-- A shared variable must be of a protected type (LRM 6.4.2.4).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: variable work.e(a).n : std.standard.integer
-- CHECK-NEXT: t.vhd:62..69: error[DT0311]: a shared variable must be of a protected type, and integer is an integer type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
  shared variable n : integer;
begin
end;
