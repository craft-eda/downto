package p is
  type t is protected procedure p;
  signal s : bit;
end package;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: TypeDeclaration@15..47
-- CHECK: SignalDeclaration@50..65
-- CHECK: End@66..69 end
-- CHECK-NEXT: Package@70..77 package
-- CHECK: input.vhd:47..47: error[DT0101]: expected 'end protected'
-- CHECK-NOT: error[
