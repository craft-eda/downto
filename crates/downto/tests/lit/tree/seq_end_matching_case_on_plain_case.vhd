entity e is end;
architecture a of e is
begin
  process
    variable x : bit;
  begin
    case x is
      when others => null;
    end case?;
    wait;
  end process;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: CaseStatement@90..141
-- CHECK-NEXT: Case@90..94 case
-- CHECK-NEXT: SimpleName@95..96
-- CHECK-NEXT: Identifier@95..96 x
-- CHECK-NEXT: Is@97..99 is
-- CHECK-NEXT: CaseStatementAlternative@106..126
-- CHECK-NEXT: When@106..110 when
-- CHECK-NEXT: Choices@111..117
-- CHECK-NEXT: Others@111..117 others
-- CHECK-NEXT: Arrow@118..120 =>
-- CHECK-NEXT: SequentialStatements@121..126
-- CHECK-NEXT: NullStatement@121..126
-- CHECK-NEXT: Null@121..125 null
-- CHECK-NEXT: Semicolon@125..126 ;
-- CHECK-NEXT: End@131..134 end
-- CHECK-NEXT: Case@135..139 case
-- CHECK-NEXT: Error@139..140
-- CHECK-NEXT: Question@139..140 ?
-- CHECK-NEXT: Semicolon@140..141 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:139..140: error[DT0101]: only a matching case statement ends with 'end case?'
-- CHECK-NOT: error[
