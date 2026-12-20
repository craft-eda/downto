architecture a of e is
begin
  g: for i in 0 to 1 generate
    package local is new work.generic_pkg generic map (n => i);
  begin
  end generate;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ForGenerate@31..146
-- CHECK: Label@31..33
-- CHECK: DefiningName@31..32
-- CHECK: ParameterSpecification@38..49
-- CHECK: DefiningName@38..39
-- CHECK: RangeExpr@43..49
-- CHECK: Literal@43..44
-- CHECK: Literal@48..49
-- CHECK: GenerateStatementBody@63..133
-- CHECK: DeclarativePart@63..122
-- CHECK: PackageInstantiation@63..122
-- CHECK: DefiningName@71..76
-- CHECK: SelectedName@84..100
-- CHECK: SimpleName@84..88
-- CHECK: GenericMapAspect@101..121
-- CHECK: AssociationList@113..121
-- CHECK: AssociationElement@114..120
-- CHECK: Formal@114..115
-- CHECK: SimpleName@114..115
-- CHECK: SimpleName@119..120
-- CHECK: ConcurrentStatements@133..133
