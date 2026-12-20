architecture a of e is
begin
  process begin
    (a, b);
    wait;
  end process;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: SequentialStatements@49..66
-- CHECK-NEXT: Error@49..56
-- CHECK-NEXT: Aggregate@49..55
-- CHECK-NEXT: LeftParen@49..50 (
-- CHECK-NEXT: ElementAssociation@50..51
-- CHECK-NEXT: SimpleName@50..51
-- CHECK-NEXT: Identifier@50..51 a
-- CHECK-NEXT: Comma@51..52 ,
-- CHECK-NEXT: ElementAssociation@53..54
-- CHECK-NEXT: SimpleName@53..54
-- CHECK-NEXT: Identifier@53..54 b
-- CHECK-NEXT: RightParen@54..55 )
-- CHECK-NEXT: Semicolon@55..56 ;
-- CHECK-NEXT: WaitStatement@61..66
-- CHECK-NEXT: Wait@61..65 wait
-- CHECK-NEXT: Semicolon@65..66 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:55..55: error[DT0101]: expected '<=' or ':='
-- CHECK-NOT: error[
