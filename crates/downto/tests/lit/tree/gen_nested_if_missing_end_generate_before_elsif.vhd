entity e is end;
architecture a of e is
  signal x, y, z : bit;
begin
  g1: if a generate
    g2: if b generate
      x <= y;
    end;
  end;
  elsif c generate
    x <= z;
  end generate g1;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: IfGenerate@72..191
-- CHECK-NEXT: Label@72..75
-- CHECK-NEXT: DefiningName@72..74
-- CHECK-NEXT: Identifier@72..74 g1
-- CHECK-NEXT: Colon@74..75 :
-- CHECK-NEXT: IfGenerateBranch@76..141
-- CHECK-NEXT: If@76..78 if
-- CHECK-NEXT: SimpleName@79..80
-- CHECK-NEXT: Identifier@79..80 a
-- CHECK-NEXT: Generate@81..89 generate
-- CHECK-NEXT: GenerateStatementBody@94..141
-- CHECK-NEXT: ConcurrentStatements@94..141
-- CHECK-NEXT: IfGenerate@94..141
-- CHECK-NEXT: Label@94..97
-- CHECK-NEXT: DefiningName@94..96
-- CHECK-NEXT: Identifier@94..96 g2
-- CHECK-NEXT: Colon@96..97 :
-- CHECK-NEXT: IfGenerateBranch@98..134
-- CHECK-NEXT: If@98..100 if
-- CHECK-NEXT: SimpleName@101..102
-- CHECK-NEXT: Identifier@101..102 b
-- CHECK-NEXT: Generate@103..111 generate
-- CHECK-NEXT: GenerateStatementBody@118..134
-- CHECK-NEXT: ConcurrentStatements@118..125
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@118..125
-- CHECK-NEXT: SimpleName@118..119
-- CHECK-NEXT: Identifier@118..119 x
-- CHECK-NEXT: LessEqual@120..122 <=
-- CHECK-NEXT: Waveform@123..124
-- CHECK-NEXT: WaveformElement@123..124
-- CHECK-NEXT: SimpleName@123..124
-- CHECK-NEXT: Identifier@123..124 y
-- CHECK-NEXT: Semicolon@124..125 ;
-- CHECK-NEXT: End@130..133 end
-- CHECK-NEXT: Semicolon@133..134 ;
-- CHECK-NEXT: End@137..140 end
-- CHECK-NEXT: Generate@140..140 missing
-- CHECK-NEXT: Semicolon@140..141 ;
-- CHECK-NEXT: IfGenerateBranch@144..172
-- CHECK-NEXT: Elsif@144..149 elsif
-- CHECK-NEXT: SimpleName@150..151
-- CHECK-NEXT: Identifier@150..151 c
-- CHECK-NEXT: Generate@152..160 generate
-- CHECK-NEXT: GenerateStatementBody@165..172
-- CHECK-NEXT: ConcurrentStatements@165..172
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@165..172
-- CHECK-NEXT: SimpleName@165..166
-- CHECK-NEXT: Identifier@165..166 x
-- CHECK-NEXT: LessEqual@167..169 <=
-- CHECK-NEXT: Waveform@170..171
-- CHECK-NEXT: WaveformElement@170..171
-- CHECK-NEXT: SimpleName@170..171
-- CHECK-NEXT: Identifier@170..171 z
-- CHECK-NEXT: Semicolon@171..172 ;
-- CHECK-NEXT: End@175..178 end
-- CHECK-NEXT: Generate@179..187 generate
-- CHECK-NEXT: ClosingName@188..190
-- CHECK-NEXT: Identifier@188..190 g1
-- CHECK-NEXT: Semicolon@190..191 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:140..140: error[DT0101]: expected the closing reserved word
-- CHECK-NOT: error[
