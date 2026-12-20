entity e is end;
architecture a of e is
  signal s : bit;
begin
  p: process
  begin
    q: process
    begin
      wait;
    end process;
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
-- CHECK-NEXT: Identifier@89..90 q
-- CHECK-NEXT: Colon@90..91 :
-- CHECK-NEXT: Process@92..99 process
-- CHECK-NEXT: Begin@104..109 begin
-- CHECK-NEXT: Wait@116..120 wait
-- CHECK-NEXT: Semicolon@120..121 ;
-- CHECK-NEXT: End@126..129 end
-- CHECK-NEXT: Process@130..137 process
-- CHECK-NEXT: Semicolon@137..138 ;
-- CHECK-NEXT: WaitStatement@143..148
-- CHECK-NEXT: Wait@143..147 wait
-- CHECK-NEXT: Semicolon@147..148 ;
-- CHECK-NEXT: End@151..154 end
-- CHECK-NEXT: Process@155..162 process
-- CHECK-NEXT: Semicolon@162..163 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:92..99: error[DT0101]: a concurrent statement is not allowed in a sequence of statements
-- CHECK-NOT: error[
