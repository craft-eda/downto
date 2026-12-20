architecture a of e is
begin
  process begin
    case? s is when others => null; end case;
    wait;
  end process;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: SequentialStatements@49..100
-- CHECK-NEXT: CaseStatement@49..90
-- CHECK-NEXT: Case@49..53 case
-- CHECK-NEXT: Question@53..54 ?
-- CHECK-NEXT: SimpleName@55..56
-- CHECK-NEXT: Identifier@55..56 s
-- CHECK-NEXT: Is@57..59 is
-- CHECK-NEXT: CaseStatementAlternative@60..80
-- CHECK-NEXT: When@60..64 when
-- CHECK-NEXT: Choices@65..71
-- CHECK-NEXT: Others@65..71 others
-- CHECK-NEXT: Arrow@72..74 =>
-- CHECK-NEXT: SequentialStatements@75..80
-- CHECK-NEXT: NullStatement@75..80
-- CHECK-NEXT: Null@75..79 null
-- CHECK-NEXT: Semicolon@79..80 ;
-- CHECK-NEXT: End@81..84 end
-- CHECK-NEXT: Case@85..89 case
-- CHECK-NEXT: Question@89..89 missing
-- CHECK-NEXT: Semicolon@89..90 ;
-- CHECK-NEXT: WaitStatement@95..100
-- CHECK-NEXT: Wait@95..99 wait
-- CHECK-NEXT: Semicolon@99..100 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:89..89: error[DT0101]: a matching case statement ends with 'end case?'
-- CHECK-NOT: error[
