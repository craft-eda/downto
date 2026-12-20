architecture a of e is
begin
  b1: block
  begin
    x <= y;
  end block b1;
  b2: block is
    signal t : bit;
  begin
  end block;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@31..132
-- CHECK-NEXT: BlockStatement@31..76
-- CHECK-NEXT: Label@31..34
-- CHECK-NEXT: DefiningName@31..33
-- CHECK-NEXT: Identifier@31..33 b1
-- CHECK-NEXT: Colon@33..34 :
-- CHECK-NEXT: Block@35..40 block
-- CHECK-NEXT: DeclarativePart@43..43
-- CHECK-NEXT: Begin@43..48 begin
-- CHECK-NEXT: ConcurrentStatements@53..60
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@53..60
-- CHECK-NEXT: SimpleName@53..54
-- CHECK-NEXT: Identifier@53..54 x
-- CHECK-NEXT: LessEqual@55..57 <=
-- CHECK-NEXT: Waveform@58..59
-- CHECK-NEXT: WaveformElement@58..59
-- CHECK-NEXT: SimpleName@58..59
-- CHECK-NEXT: Identifier@58..59 y
-- CHECK-NEXT: Semicolon@59..60 ;
-- CHECK-NEXT: End@63..66 end
-- CHECK-NEXT: Block@67..72 block
-- CHECK-NEXT: ClosingName@73..75
-- CHECK-NEXT: Identifier@73..75 b1
-- CHECK-NEXT: Semicolon@75..76 ;
-- CHECK-NEXT: BlockStatement@79..132
-- CHECK-NEXT: Label@79..82
-- CHECK-NEXT: DefiningName@79..81
-- CHECK-NEXT: Identifier@79..81 b2
-- CHECK-NEXT: Colon@81..82 :
-- CHECK-NEXT: Block@83..88 block
-- CHECK-NEXT: Is@89..91 is
-- CHECK-NEXT: DeclarativePart@96..111
-- CHECK-NEXT: SignalDeclaration@96..111
-- CHECK-NEXT: Signal@96..102 signal
-- CHECK-NEXT: IdentifierList@103..104
-- CHECK-NEXT: DefiningName@103..104
-- CHECK-NEXT: Identifier@103..104 t
-- CHECK-NEXT: Colon@105..106 :
-- CHECK-NEXT: SubtypeIndication@107..110
-- CHECK-NEXT: SimpleName@107..110
-- CHECK-NEXT: Identifier@107..110 bit
-- CHECK-NEXT: Semicolon@110..111 ;
-- CHECK-NEXT: Begin@114..119 begin
-- CHECK-NEXT: ConcurrentStatements@122..122
-- CHECK-NEXT: End@122..125 end
-- CHECK-NEXT: Block@126..131 block
-- CHECK-NEXT: Semicolon@131..132 ;
