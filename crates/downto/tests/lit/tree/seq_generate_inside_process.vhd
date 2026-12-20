entity e is end;
architecture a of e is
  signal s : bit;
begin
  p: process
  begin
    g: for i in 0 to 1 generate
      s <= '1';
    end generate;
    wait;
  end process;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ProcessStatement@66..175
-- CHECK-NEXT: Label@66..68
-- CHECK-NEXT: DefiningName@66..67
-- CHECK-NEXT: Identifier@66..67 p
-- CHECK-NEXT: Colon@67..68 :
-- CHECK-NEXT: Process@69..76 process
-- CHECK-NEXT: DeclarativePart@79..79
-- CHECK-NEXT: Begin@79..84 begin
-- CHECK-NEXT: SequentialStatements@89..160
-- CHECK-NEXT: Error@89..150
-- CHECK-NEXT: Label@89..91
-- CHECK-NEXT: DefiningName@89..90
-- CHECK-NEXT: Identifier@89..90 g
-- CHECK-NEXT: Colon@90..91 :
-- CHECK-NEXT: For@92..95 for
-- CHECK-NEXT: Identifier@96..97 i
-- CHECK-NEXT: In@98..100 in
-- CHECK-NEXT: DecimalLiteral@101..102 0
-- CHECK-NEXT: To@103..105 to
-- CHECK-NEXT: DecimalLiteral@106..107 1
-- CHECK-NEXT: Generate@108..116 generate
-- CHECK-NEXT: Identifier@123..124 s
-- CHECK-NEXT: LessEqual@125..127 <=
-- CHECK-NEXT: CharacterLiteral@128..131 '1'
-- CHECK-NEXT: Semicolon@131..132 ;
-- CHECK-NEXT: End@137..140 end
-- CHECK-NEXT: Generate@141..149 generate
-- CHECK-NEXT: Semicolon@149..150 ;
-- CHECK-NEXT: WaitStatement@155..160
-- CHECK-NEXT: Wait@155..159 wait
-- CHECK-NEXT: Semicolon@159..160 ;
-- CHECK-NEXT: End@163..166 end
-- CHECK-NEXT: Process@167..174 process
-- CHECK-NEXT: Semicolon@174..175 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:92..95: error[DT0101]: a concurrent statement is not allowed in a sequence of statements
-- CHECK-NOT: error[
