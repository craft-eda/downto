architecture a of e is
begin
  q <= guarded transport d after 2 ns;
  r <= guarded reject 1 ns inertial d after 3 ns;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@31..117
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@31..67
-- CHECK-NEXT: SimpleName@31..32
-- CHECK-NEXT: Identifier@31..32 q
-- CHECK-NEXT: LessEqual@33..35 <=
-- CHECK-NEXT: Guarded@36..43 guarded
-- CHECK-NEXT: DelayMechanism@44..53
-- CHECK-NEXT: Transport@44..53 transport
-- CHECK-NEXT: Waveform@54..66
-- CHECK-NEXT: WaveformElement@54..66
-- CHECK-NEXT: SimpleName@54..55
-- CHECK-NEXT: Identifier@54..55 d
-- CHECK-NEXT: After@56..61 after
-- CHECK-NEXT: PhysicalLiteral@62..66
-- CHECK-NEXT: DecimalLiteral@62..63 2
-- CHECK-NEXT: SimpleName@64..66
-- CHECK-NEXT: Identifier@64..66 ns
-- CHECK-NEXT: Semicolon@66..67 ;
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@70..117
-- CHECK-NEXT: SimpleName@70..71
-- CHECK-NEXT: Identifier@70..71 r
-- CHECK-NEXT: LessEqual@72..74 <=
-- CHECK-NEXT: Guarded@75..82 guarded
-- CHECK-NEXT: DelayMechanism@83..103
-- CHECK-NEXT: Reject@83..89 reject
-- CHECK-NEXT: PhysicalLiteral@90..94
-- CHECK-NEXT: DecimalLiteral@90..91 1
-- CHECK-NEXT: SimpleName@92..94
-- CHECK-NEXT: Identifier@92..94 ns
-- CHECK-NEXT: Inertial@95..103 inertial
-- CHECK-NEXT: Waveform@104..116
-- CHECK-NEXT: WaveformElement@104..116
-- CHECK-NEXT: SimpleName@104..105
-- CHECK-NEXT: Identifier@104..105 d
-- CHECK-NEXT: After@106..111 after
-- CHECK-NEXT: PhysicalLiteral@112..116
-- CHECK-NEXT: DecimalLiteral@112..113 3
-- CHECK-NEXT: SimpleName@114..116
-- CHECK-NEXT: Identifier@114..116 ns
-- CHECK-NEXT: Semicolon@116..117 ;
