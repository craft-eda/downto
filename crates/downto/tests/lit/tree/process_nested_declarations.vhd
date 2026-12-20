architecture rtl of e is
begin
  process
    function f return bit is begin return '0'; end;
    procedure q is begin null; end procedure;
    type r is record a : bit; end record;
    type u is range 0 to 9 units x; y = 10 x; end units;
  begin
    wait;
  end process;
end;
package later is end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ProcessStatement@33..270
-- CHECK: DeclarativePart@45..237
-- CHECK: SubprogramBody@45..92
-- CHECK: SubprogramSpecification@45..66
-- CHECK: DefiningName@54..55
-- CHECK: SimpleName@63..66
-- CHECK: DeclarativePart@70..70
-- CHECK: SequentialStatements@76..87
-- CHECK: ReturnStatement@76..87
-- CHECK: Literal@83..86
-- CHECK: SubprogramBody@97..138
-- CHECK: SubprogramSpecification@97..108
-- CHECK: DefiningName@107..108
-- CHECK: DeclarativePart@112..112
-- CHECK: SequentialStatements@118..123
-- CHECK: NullStatement@118..123
-- CHECK: TypeDeclaration@143..180
-- CHECK: DefiningName@148..149
-- CHECK: RecordTypeDefinition@153..179
-- CHECK: ElementDeclaration@160..168
-- CHECK: IdentifierList@160..161
-- CHECK: DefiningName@160..161
-- CHECK: SubtypeIndication@164..167
-- CHECK: SimpleName@164..167
-- CHECK: TypeDeclaration@185..237
-- CHECK: DefiningName@190..191
-- CHECK: PhysicalTypeDefinition@195..236
-- CHECK: RangeExpr@201..207
-- CHECK: Literal@201..202
-- CHECK: Literal@206..207
-- CHECK: PrimaryUnitDeclaration@214..216
-- CHECK: DefiningName@214..215
-- CHECK: SecondaryUnitDeclaration@217..226
-- CHECK: DefiningName@217..218
-- CHECK: PhysicalLiteral@221..225
-- CHECK: SimpleName@224..225
-- CHECK: SequentialStatements@250..255
-- CHECK: WaitStatement@250..255
