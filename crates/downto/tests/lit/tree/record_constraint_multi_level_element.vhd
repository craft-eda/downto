package p is
  subtype s is rec(a(open)(7 downto 0), b(3 downto 0));
  subtype n is rec(a(b(1 to 2)), c(0 to 3)(d(open)));
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: IndexConstraint@31..
-- CHECK: RecordConstraint@31..67
-- CHECK-NEXT: LeftParen@31..32 (
-- CHECK-NEXT: RecordElementConstraint@32..51
-- CHECK-NEXT: SimpleName@32..33
-- CHECK-NEXT: Identifier@32..33 a
-- CHECK-NEXT: ArrayConstraint@33..51
-- CHECK-NEXT: IndexConstraint@33..39
-- CHECK: IndexConstraint@39..51
-- CHECK: RecordElementConstraint@53..66
-- CHECK: RecordConstraint@87..121
-- CHECK-NEXT: LeftParen@87..88 (
-- CHECK-NEXT: RecordElementConstraint@88..100
-- CHECK-NEXT: SimpleName@88..89
-- CHECK-NEXT: Identifier@88..89 a
-- CHECK-NEXT: RecordConstraint@89..100
-- CHECK: RecordElementConstraint@102..120
-- CHECK-NEXT: SimpleName@102..103
-- CHECK-NEXT: Identifier@102..103 c
-- CHECK-NEXT: ArrayConstraint@103..120
-- CHECK-NEXT: IndexConstraint@103..111
-- CHECK: RecordConstraint@111..120
-- CHECK-NOT: error[
