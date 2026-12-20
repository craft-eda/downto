architecture a of e is
begin
  process begin
    case s is
      when others => null;
  end process;
end architecture a;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ArchitectureBody@0..120
-- CHECK-NEXT: Architecture@0..12 architecture
-- CHECK-NEXT: DefiningName@13..14
-- CHECK-NEXT: Identifier@13..14 a
-- CHECK-NEXT: Of@15..17 of
-- CHECK-NEXT: SimpleName@18..19
-- CHECK-NEXT: Identifier@18..19 e
-- CHECK-NEXT: Is@20..22 is
-- CHECK-NEXT: DeclarativePart@23..23
-- CHECK-NEXT: Begin@23..28 begin
-- CHECK-NEXT: ConcurrentStatements@31..100
-- CHECK-NEXT: ProcessStatement@31..100
-- CHECK-NEXT: Process@31..38 process
-- CHECK-NEXT: DeclarativePart@39..39
-- CHECK-NEXT: Begin@39..44 begin
-- CHECK-NEXT: SequentialStatements@49..85
-- CHECK-NEXT: CaseStatement@49..85
-- CHECK-NEXT: Case@49..53 case
-- CHECK-NEXT: SimpleName@54..55
-- CHECK-NEXT: Identifier@54..55 s
-- CHECK-NEXT: Is@56..58 is
-- CHECK-NEXT: CaseStatementAlternative@65..85
-- CHECK-NEXT: When@65..69 when
-- CHECK-NEXT: Choices@70..76
-- CHECK-NEXT: Others@70..76 others
-- CHECK-NEXT: Arrow@77..79 =>
-- CHECK-NEXT: SequentialStatements@80..85
-- CHECK-NEXT: NullStatement@80..85
-- CHECK-NEXT: Null@80..84 null
-- CHECK-NEXT: Semicolon@84..85 ;
-- CHECK-NEXT: End@85..85 missing
-- CHECK-NEXT: Case@85..85 missing
-- CHECK-NEXT: Semicolon@85..85 missing
-- CHECK-NEXT: End@88..91 end
-- CHECK-NEXT: Process@92..99 process
-- CHECK-NEXT: Semicolon@99..100 ;
-- CHECK-NEXT: End@101..104 end
-- CHECK-NEXT: Architecture@105..117 architecture
-- CHECK-NEXT: ClosingName@118..119
-- CHECK-NEXT: Identifier@118..119 a
-- CHECK-NEXT: Semicolon@119..120 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:85..85: error[DT0101]: expected 'end case'
-- CHECK-NOT: error[
