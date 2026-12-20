architecture a of e is
begin
  process begin
    n1: null;
    w1: wait for 1 ns;
    a1: assert true;
    r1: report "x";
    s1: s <= '1';
    v1: v := 2;
    c1: proc(3);
    x1: exit;
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@49..197
-- CHECK-NEXT: NullStatement@49..58
-- CHECK-NEXT: Label@49..52
-- CHECK-NEXT: DefiningName@49..51
-- CHECK-NEXT: Identifier@49..51 n1
-- CHECK-NEXT: Colon@51..52 :
-- CHECK-NEXT: Null@53..57 null
-- CHECK-NEXT: Semicolon@57..58 ;
-- CHECK-NEXT: WaitStatement@63..81
-- CHECK-NEXT: Label@63..66
-- CHECK-NEXT: DefiningName@63..65
-- CHECK-NEXT: Identifier@63..65 w1
-- CHECK-NEXT: Colon@65..66 :
-- CHECK-NEXT: Wait@67..71 wait
-- CHECK-NEXT: TimeoutClause@72..80
-- CHECK-NEXT: For@72..75 for
-- CHECK-NEXT: PhysicalLiteral@76..80
-- CHECK-NEXT: DecimalLiteral@76..77 1
-- CHECK-NEXT: SimpleName@78..80
-- CHECK-NEXT: Identifier@78..80 ns
-- CHECK-NEXT: Semicolon@80..81 ;
-- CHECK-NEXT: AssertionStatement@86..102
-- CHECK-NEXT: Label@86..89
-- CHECK-NEXT: DefiningName@86..88
-- CHECK-NEXT: Identifier@86..88 a1
-- CHECK-NEXT: Colon@88..89 :
-- CHECK-NEXT: Assert@90..96 assert
-- CHECK-NEXT: SimpleName@97..101
-- CHECK-NEXT: Identifier@97..101 true
-- CHECK-NEXT: Semicolon@101..102 ;
-- CHECK-NEXT: ReportStatement@107..122
-- CHECK-NEXT: Label@107..110
-- CHECK-NEXT: DefiningName@107..109
-- CHECK-NEXT: Identifier@107..109 r1
-- CHECK-NEXT: Colon@109..110 :
-- CHECK-NEXT: Report@111..117 report
-- CHECK-NEXT: Literal@118..121
-- CHECK-NEXT: StringLiteral@118..121 "x"
-- CHECK-NEXT: Semicolon@121..122 ;
-- CHECK-NEXT: SimpleSignalAssignment@127..140
-- CHECK-NEXT: Label@127..130
-- CHECK-NEXT: DefiningName@127..129
-- CHECK-NEXT: Identifier@127..129 s1
-- CHECK-NEXT: Colon@129..130 :
-- CHECK-NEXT: SimpleName@131..132
-- CHECK-NEXT: Identifier@131..132 s
-- CHECK-NEXT: LessEqual@133..135 <=
-- CHECK-NEXT: Waveform@136..139
-- CHECK-NEXT: WaveformElement@136..139
-- CHECK-NEXT: Literal@136..139
-- CHECK-NEXT: CharacterLiteral@136..139 '1'
-- CHECK-NEXT: Semicolon@139..140 ;
-- CHECK-NEXT: SimpleVariableAssignment@145..156
-- CHECK-NEXT: Label@145..148
-- CHECK-NEXT: DefiningName@145..147
-- CHECK-NEXT: Identifier@145..147 v1
-- CHECK-NEXT: Colon@147..148 :
-- CHECK-NEXT: SimpleName@149..150
-- CHECK-NEXT: Identifier@149..150 v
-- CHECK-NEXT: Assign@151..153 :=
-- CHECK-NEXT: Literal@154..155
-- CHECK-NEXT: DecimalLiteral@154..155 2
-- CHECK-NEXT: Semicolon@155..156 ;
-- CHECK-NEXT: ProcedureCallStatement@161..173
-- CHECK-NEXT: Label@161..164
-- CHECK-NEXT: DefiningName@161..163
-- CHECK-NEXT: Identifier@161..163 c1
-- CHECK-NEXT: Colon@163..164 :
-- CHECK-NEXT: Application@165..172
-- CHECK-NEXT: SimpleName@165..169
-- CHECK-NEXT: Identifier@165..169 proc
-- CHECK-NEXT: AssociationList@169..172
-- CHECK-NEXT: LeftParen@169..170 (
-- CHECK-NEXT: AssociationElement@170..171
-- CHECK-NEXT: Literal@170..171
-- CHECK-NEXT: DecimalLiteral@170..171 3
-- CHECK-NEXT: RightParen@171..172 )
-- CHECK-NEXT: Semicolon@172..173 ;
-- CHECK-NEXT: ExitStatement@178..187
-- CHECK-NEXT: Label@178..181
-- CHECK-NEXT: DefiningName@178..180
-- CHECK-NEXT: Identifier@178..180 x1
-- CHECK-NEXT: Colon@180..181 :
-- CHECK-NEXT: Exit@182..186 exit
-- CHECK-NEXT: Semicolon@186..187 ;
-- CHECK-NEXT: WaitStatement@192..197
-- CHECK-NEXT: Wait@192..196 wait
-- CHECK-NEXT: Semicolon@196..197 ;
