-- A file named more than once for the same library is read once.
-- RUN: downto units e.vhd e.vhd ./e.vhd work=e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: order work.e
-- CHECK-NOT: {{[a-z]+}}
-- FILE: e.vhd
entity e is
end;
