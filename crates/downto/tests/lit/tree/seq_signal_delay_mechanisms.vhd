architecture a of e is
begin
  process begin
    s <= transport d after 3 ns;
    s <= inertial d after 3 ns;
    s <= reject 1 ns inertial d after 3 ns;
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@49..163
-- CHECK-NEXT: SimpleSignalAssignment@49..77
-- CHECK-NEXT: SimpleName@49..50
-- CHECK-NEXT: Identifier@49..50 s
-- CHECK-NEXT: LessEqual@51..53 <=
-- CHECK-NEXT: DelayMechanism@54..63
-- CHECK-NEXT: Transport@54..63 transport
-- CHECK-NEXT: Waveform@64..76
-- CHECK-NEXT: WaveformElement@64..76
-- CHECK-NEXT: SimpleName@64..65
-- CHECK-NEXT: Identifier@64..65 d
-- CHECK-NEXT: After@66..71 after
-- CHECK-NEXT: PhysicalLiteral@72..76
-- CHECK-NEXT: DecimalLiteral@72..73 3
-- CHECK-NEXT: SimpleName@74..76
-- CHECK-NEXT: Identifier@74..76 ns
-- CHECK-NEXT: Semicolon@76..77 ;
-- CHECK-NEXT: SimpleSignalAssignment@82..109
-- CHECK-NEXT: SimpleName@82..83
-- CHECK-NEXT: Identifier@82..83 s
-- CHECK-NEXT: LessEqual@84..86 <=
-- CHECK-NEXT: DelayMechanism@87..95
-- CHECK-NEXT: Inertial@87..95 inertial
-- CHECK-NEXT: Waveform@96..108
-- CHECK-NEXT: WaveformElement@96..108
-- CHECK-NEXT: SimpleName@96..97
-- CHECK-NEXT: Identifier@96..97 d
-- CHECK-NEXT: After@98..103 after
-- CHECK-NEXT: PhysicalLiteral@104..108
-- CHECK-NEXT: DecimalLiteral@104..105 3
-- CHECK-NEXT: SimpleName@106..108
-- CHECK-NEXT: Identifier@106..108 ns
-- CHECK-NEXT: Semicolon@108..109 ;
-- CHECK-NEXT: SimpleSignalAssignment@114..153
-- CHECK-NEXT: SimpleName@114..115
-- CHECK-NEXT: Identifier@114..115 s
-- CHECK-NEXT: LessEqual@116..118 <=
-- CHECK-NEXT: DelayMechanism@119..139
-- CHECK-NEXT: Reject@119..125 reject
-- CHECK-NEXT: PhysicalLiteral@126..130
-- CHECK-NEXT: DecimalLiteral@126..127 1
-- CHECK-NEXT: SimpleName@128..130
-- CHECK-NEXT: Identifier@128..130 ns
-- CHECK-NEXT: Inertial@131..139 inertial
-- CHECK-NEXT: Waveform@140..152
-- CHECK-NEXT: WaveformElement@140..152
-- CHECK-NEXT: SimpleName@140..141
-- CHECK-NEXT: Identifier@140..141 d
-- CHECK-NEXT: After@142..147 after
-- CHECK-NEXT: PhysicalLiteral@148..152
-- CHECK-NEXT: DecimalLiteral@148..149 3
-- CHECK-NEXT: SimpleName@150..152
-- CHECK-NEXT: Identifier@150..152 ns
-- CHECK-NEXT: Semicolon@152..153 ;
-- CHECK-NEXT: WaitStatement@158..163
-- CHECK-NEXT: Wait@158..162 wait
-- CHECK-NEXT: Semicolon@162..163 ;
