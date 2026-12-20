architecture a of e is
begin
  b: block
    package helper is
      function twice(x : integer) return integer;
    end package;
    package body helper is
      function twice(x : integer) return integer is
      begin
        return 2 * x;
      end function;
    end package body;
  begin
  end block b;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: BlockStatement@31..306
-- CHECK: Label@31..33
-- CHECK: DefiningName@31..32
-- CHECK: DeclarativePart@44..283
-- CHECK: PackageDeclaration@44..128
-- CHECK: DefiningName@52..58
-- CHECK: DeclarativePart@68..111
-- CHECK: SubprogramDeclaration@68..111
-- CHECK: SubprogramSpecification@68..110
-- CHECK: DefiningName@77..82
-- CHECK: ParameterList@82..95
-- CHECK: InterfaceList@82..95
-- CHECK: InterfaceObjectDeclaration@83..94
-- CHECK: IdentifierList@83..84
-- CHECK: DefiningName@83..84
-- CHECK: SubtypeIndication@87..94
-- CHECK: SimpleName@87..94
-- CHECK: SimpleName@103..110
-- CHECK: PackageBody@133..283
-- CHECK: DefiningName@146..152
-- CHECK: DeclarativePart@162..261
-- CHECK: SubprogramBody@162..261
-- CHECK: SubprogramSpecification@162..204
-- CHECK: DefiningName@171..176
-- CHECK: ParameterList@176..189
-- CHECK: InterfaceList@176..189
-- CHECK: InterfaceObjectDeclaration@177..188
-- CHECK: IdentifierList@177..178
-- CHECK: DefiningName@177..178
-- CHECK: SubtypeIndication@181..188
-- CHECK: SimpleName@181..188
-- CHECK: SimpleName@197..204
-- CHECK: DeclarativePart@214..214
-- CHECK: SequentialStatements@228..241
-- CHECK: ReturnStatement@228..241
-- CHECK: BinaryExpr@235..240
-- CHECK: Literal@235..236
-- CHECK: SimpleName@239..240
-- CHECK: ConcurrentStatements@294..294
-- CHECK: ClosingName@304..305
