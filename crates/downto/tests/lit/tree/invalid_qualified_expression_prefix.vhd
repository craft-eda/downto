package p is
  constant a : t := f(x)'(1);
  constant b : t := work.t'(1);
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: QualifiedExpr@33..41
-- CHECK: QualifiedExpr@63..73
-- CHECK: input.vhd:33..37: error[DT0101]: the prefix of a qualified expression must be a type mark
-- CHECK-NOT: error[
