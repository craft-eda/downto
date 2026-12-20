package p is
  subtype s is integer range a'range(1);
  type t is range a'reverse_range(2);
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: error[
-- CHECK: RangeConstraint@36..52
-- CHECK-NEXT: Range@36..41 range
-- CHECK-NEXT: Application@42..52
-- CHECK-NEXT: AttributeName@42..49
-- CHECK: RangeTypeDefinition@66..90
-- CHECK-NEXT: Range@66..71 range
-- CHECK-NEXT: Application@72..90
-- CHECK-NEXT: AttributeName@72..87
-- CHECK-NOT: error[
