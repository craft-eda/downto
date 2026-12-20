architecture a of e is
begin
  process begin
    <<signal .tb.dut.state : state_t>> <= force idle;
    <<signal .tb.dut.state : state_t>> <= release;
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@49..159
-- CHECK-NEXT: SimpleForceAssignment@49..98
-- CHECK-NEXT: ExternalName@49..83
-- CHECK-NEXT: DoubleLess@49..51 <<
-- CHECK-NEXT: Signal@51..57 signal
-- CHECK-NEXT: ExternalPathname@58..71
-- CHECK-NEXT: Dot@58..59 .
-- CHECK-NEXT: Identifier@59..61 tb
-- CHECK-NEXT: Dot@61..62 .
-- CHECK-NEXT: Identifier@62..65 dut
-- CHECK-NEXT: Dot@65..66 .
-- CHECK-NEXT: Identifier@66..71 state
-- CHECK-NEXT: Colon@72..73 :
-- CHECK-NEXT: SubtypeIndication@74..81
-- CHECK-NEXT: SimpleName@74..81
-- CHECK-NEXT: Identifier@74..81 state_t
-- CHECK-NEXT: DoubleGreater@81..83 >>
-- CHECK-NEXT: LessEqual@84..86 <=
-- CHECK-NEXT: Force@87..92 force
-- CHECK-NEXT: SimpleName@93..97
-- CHECK-NEXT: Identifier@93..97 idle
-- CHECK-NEXT: Semicolon@97..98 ;
-- CHECK-NEXT: SimpleReleaseAssignment@103..149
-- CHECK-NEXT: ExternalName@103..137
-- CHECK-NEXT: DoubleLess@103..105 <<
-- CHECK-NEXT: Signal@105..111 signal
-- CHECK-NEXT: ExternalPathname@112..125
-- CHECK-NEXT: Dot@112..113 .
-- CHECK-NEXT: Identifier@113..115 tb
-- CHECK-NEXT: Dot@115..116 .
-- CHECK-NEXT: Identifier@116..119 dut
-- CHECK-NEXT: Dot@119..120 .
-- CHECK-NEXT: Identifier@120..125 state
-- CHECK-NEXT: Colon@126..127 :
-- CHECK-NEXT: SubtypeIndication@128..135
-- CHECK-NEXT: SimpleName@128..135
-- CHECK-NEXT: Identifier@128..135 state_t
-- CHECK-NEXT: DoubleGreater@135..137 >>
-- CHECK-NEXT: LessEqual@138..140 <=
-- CHECK-NEXT: Release@141..148 release
-- CHECK-NEXT: Semicolon@148..149 ;
-- CHECK-NEXT: WaitStatement@154..159
-- CHECK-NEXT: Wait@154..158 wait
-- CHECK-NEXT: Semicolon@158..159 ;
