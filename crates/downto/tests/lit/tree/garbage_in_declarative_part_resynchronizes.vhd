package p is
  42 garbage here;
  constant b : bit := '1';
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: DeclarativePart@15..58
-- CHECK-NEXT: Error@15..31
-- CHECK: ConstantDeclaration@34..58
-- CHECK: input.vhd:15..17: error[DT0101]: expected a declaration
-- CHECK-NOT: error[
