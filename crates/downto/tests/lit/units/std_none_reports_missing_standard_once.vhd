-- Without the bundled STD and without a host STANDARD, one diagnostic covers the project.
-- RUN: not downto units --std=none a.vhd b.vhd 2>&1 | FileCheck %s
-- CHECK: work.a entity
-- CHECK: a.vhd:7..8: error[DT0202]: no package std.standard, which every design unit uses implicitly
-- CHECK-NOT: error
-- FILE: a.vhd
entity a is
end;
architecture rtl of a is
begin
end;
-- FILE: b.vhd
entity b is
end;
