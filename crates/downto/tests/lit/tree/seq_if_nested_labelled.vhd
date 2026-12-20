architecture a of e is
begin
  process begin
    outer: if a then
      inner: if b then
        x := 1;
      end if inner;
    end if outer;
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@49..152
-- CHECK-NEXT: IfStatement@49..142
-- CHECK-NEXT: Label@49..55
-- CHECK-NEXT: DefiningName@49..54
-- CHECK-NEXT: Identifier@49..54 outer
-- CHECK-NEXT: Colon@54..55 :
-- CHECK-NEXT: IfBranch@56..124
-- CHECK-NEXT: If@56..58 if
-- CHECK-NEXT: SimpleName@59..60
-- CHECK-NEXT: Identifier@59..60 a
-- CHECK-NEXT: Then@61..65 then
-- CHECK-NEXT: SequentialStatements@72..124
-- CHECK-NEXT: IfStatement@72..124
-- CHECK-NEXT: Label@72..78
-- CHECK-NEXT: DefiningName@72..77
-- CHECK-NEXT: Identifier@72..77 inner
-- CHECK-NEXT: Colon@77..78 :
-- CHECK-NEXT: IfBranch@79..104
-- CHECK-NEXT: If@79..81 if
-- CHECK-NEXT: SimpleName@82..83
-- CHECK-NEXT: Identifier@82..83 b
-- CHECK-NEXT: Then@84..88 then
-- CHECK-NEXT: SequentialStatements@97..104
-- CHECK-NEXT: SimpleVariableAssignment@97..104
-- CHECK-NEXT: SimpleName@97..98
-- CHECK-NEXT: Identifier@97..98 x
-- CHECK-NEXT: Assign@99..101 :=
-- CHECK-NEXT: Literal@102..103
-- CHECK-NEXT: DecimalLiteral@102..103 1
-- CHECK-NEXT: Semicolon@103..104 ;
-- CHECK-NEXT: End@111..114 end
-- CHECK-NEXT: If@115..117 if
-- CHECK-NEXT: ClosingName@118..123
-- CHECK-NEXT: Identifier@118..123 inner
-- CHECK-NEXT: Semicolon@123..124 ;
-- CHECK-NEXT: End@129..132 end
-- CHECK-NEXT: If@133..135 if
-- CHECK-NEXT: ClosingName@136..141
-- CHECK-NEXT: Identifier@136..141 outer
-- CHECK-NEXT: Semicolon@141..142 ;
-- CHECK-NEXT: WaitStatement@147..152
-- CHECK-NEXT: Wait@147..151 wait
-- CHECK-NEXT: Semicolon@151..152 ;
