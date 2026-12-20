architecture a of e is
begin
  process
    signal s : bit;
    component c end component;
  begin
    wait;
  end process;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ProcessStatement@31..122
-- CHECK-NEXT: Process@31..38 process
-- CHECK-NEXT: DeclarativePart@43..89
-- CHECK-NEXT: SignalDeclaration@43..58
-- CHECK-NEXT: Signal@43..49 signal
-- CHECK-NEXT: IdentifierList@50..51
-- CHECK-NEXT: DefiningName@50..51
-- CHECK-NEXT: Identifier@50..51 s
-- CHECK-NEXT: Colon@52..53 :
-- CHECK-NEXT: SubtypeIndication@54..57
-- CHECK-NEXT: SimpleName@54..57
-- CHECK-NEXT: Identifier@54..57 bit
-- CHECK-NEXT: Semicolon@57..58 ;
-- CHECK-NEXT: ComponentDeclaration@63..89
-- CHECK-NEXT: Component@63..72 component
-- CHECK-NEXT: DefiningName@73..74
-- CHECK-NEXT: Identifier@73..74 c
-- CHECK-NEXT: End@75..78 end
-- CHECK-NEXT: Component@79..88 component
-- CHECK-NEXT: Semicolon@88..89 ;
-- CHECK-NEXT: Begin@92..97 begin
-- CHECK-NEXT: SequentialStatements@102..107
-- CHECK-NEXT: WaitStatement@102..107
-- CHECK-NEXT: Wait@102..106 wait
-- CHECK-NEXT: Semicolon@106..107 ;
-- CHECK-NEXT: End@110..113 end
-- CHECK-NEXT: Process@114..121 process
-- CHECK-NEXT: Semicolon@121..122 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:43..49: error[DT0107]: declaration is not allowed in this declarative region
-- CHECK: input.vhd:63..72: error[DT0107]: declaration is not allowed in this declarative region
-- CHECK-NOT: error[
