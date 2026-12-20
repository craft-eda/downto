package p is
  constant n : integer := 3;
  constant z : integer := p.n;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: 39..40 Literal : integer
-- CHECK: input.vhd:68..71: error[DT0307]: 1 construct in this design unit is outside the checked subset
-- CHECK-NOT: error
