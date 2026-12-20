architecture a of e is
begin
  process begin
    case s is
    end case;
    wait;
  end process;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: SequentialStatements@49..82
-- CHECK-NEXT: CaseStatement@49..72
-- CHECK-NEXT: Case@49..53 case
-- CHECK-NEXT: SimpleName@54..55
-- CHECK-NEXT: Identifier@54..55 s
-- CHECK-NEXT: Is@56..58 is
-- CHECK-NEXT: End@63..66 end
-- CHECK-NEXT: Case@67..71 case
-- CHECK-NEXT: Semicolon@71..72 ;
-- CHECK-NEXT: WaitStatement@77..82
-- CHECK-NEXT: Wait@77..81 wait
-- CHECK-NEXT: Semicolon@81..82 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:58..58: error[DT0101]: expected 'when'
-- CHECK-NOT: error[
