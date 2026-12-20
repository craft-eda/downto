package p is
  pure function f is new g;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: SubprogramInstantiation@15..40
-- CHECK: input.vhd:15..19: error[DT0101]: a subprogram instantiation has no purity
-- CHECK-NOT: error[
