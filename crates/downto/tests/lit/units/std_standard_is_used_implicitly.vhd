-- Every design unit implicitly uses STD.STANDARD, which the bundled STD supplies.
-- RUN: downto units e.vhd | FileCheck %s
-- CHECK: bundled std.standard
-- CHECK-NEXT: work.e entity e.vhd:0..16
-- CHECK-NEXT: order work.e
-- CHECK-NOT: {{[a-z]+}}
-- FILE: e.vhd
entity e is
end;
