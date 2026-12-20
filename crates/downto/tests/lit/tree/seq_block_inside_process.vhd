entity e is end;
architecture a of e is
  signal s : bit;
begin
  p: process
  begin
    b: block
    begin
      s <= '1';
    end block;
    wait;
  end process;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ProcessStatement@66..163
-- CHECK-NEXT: Label@66..68
-- CHECK-NEXT: DefiningName@66..67
-- CHECK-NEXT: Identifier@66..67 p
-- CHECK-NEXT: Colon@67..68 :
-- CHECK-NEXT: Process@69..76 process
-- CHECK-NEXT: DeclarativePart@79..79
-- CHECK-NEXT: Begin@79..84 begin
-- CHECK-NEXT: SequentialStatements@89..148
-- CHECK-NEXT: Error@89..138
-- CHECK-NEXT: Label@89..91
-- CHECK-NEXT: DefiningName@89..90
-- CHECK-NEXT: Identifier@89..90 b
-- CHECK-NEXT: Colon@90..91 :
-- CHECK-NEXT: Block@92..97 block
-- CHECK-NEXT: Begin@102..107 begin
-- CHECK-NEXT: Identifier@114..115 s
-- CHECK-NEXT: LessEqual@116..118 <=
-- CHECK-NEXT: CharacterLiteral@119..122 '1'
-- CHECK-NEXT: Semicolon@122..123 ;
-- CHECK-NEXT: End@128..131 end
-- CHECK-NEXT: Block@132..137 block
-- CHECK-NEXT: Semicolon@137..138 ;
-- CHECK-NEXT: WaitStatement@143..148
-- CHECK-NEXT: Wait@143..147 wait
-- CHECK-NEXT: Semicolon@147..148 ;
-- CHECK-NEXT: End@151..154 end
-- CHECK-NEXT: Process@155..162 process
-- CHECK-NEXT: Semicolon@162..163 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:92..97: error[DT0101]: a concurrent statement is not allowed in a sequence of statements
-- CHECK-NOT: error[
