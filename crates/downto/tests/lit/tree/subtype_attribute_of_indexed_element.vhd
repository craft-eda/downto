package p is
  subtype code_t is bank(0).raw'subtype;
  subtype word_t is bank'element;
  subtype slice_t is word_t(3 downto 0);
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SubtypeIndication@33..52
-- CHECK-NEXT: AttributeName@33..52
-- CHECK-NEXT: SelectedName@33..44
-- CHECK-NEXT: Application@33..40
-- CHECK: Tick@44..45 '
-- CHECK-NEXT: Subtype@45..52 subtype
-- CHECK: SubtypeIndication@109..127
-- CHECK-NEXT: SimpleName@109..115
-- CHECK-NEXT: Identifier@109..115 word_t
-- CHECK-NEXT: IndexConstraint@115..127
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK-NOT: error[
