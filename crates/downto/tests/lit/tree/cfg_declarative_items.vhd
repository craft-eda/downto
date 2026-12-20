configuration c of top is
  use work.pkg.all;
  attribute note of c : configuration is "top level";
  group g : pair (u1, u2);
  for rtl
    use work.cells.all;
    for u1 : cell use entity cell; end for;
  end for;
end c;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConfigurationDeclaration@0..222
-- CHECK: DefiningName@14..15
-- CHECK: SimpleName@19..22
-- CHECK: DeclarativePart@28..126
-- CHECK: UseClause@28..45
-- CHECK: SelectedName@32..44
-- CHECK: SelectedName@32..40
-- CHECK: SimpleName@32..36
-- CHECK: AttributeSpecification@48..99
-- CHECK: SimpleName@58..62
-- CHECK: EntitySpecification@66..83
-- CHECK: EntityNameList@66..67
-- CHECK: EntityDesignator@66..67
-- CHECK: Literal@87..98
-- CHECK: GroupDeclaration@102..126
-- CHECK: DefiningName@108..109
-- CHECK: SimpleName@112..116
-- CHECK: GroupConstituentList@117..125
-- CHECK: SimpleName@118..120
-- CHECK: SimpleName@122..124
-- CHECK: BlockConfiguration@129..215
-- CHECK: BlockSpecification@133..136
-- CHECK: SimpleName@133..136
-- CHECK: UseClause@141..160
-- CHECK: SelectedName@145..159
-- CHECK: SelectedName@145..155
-- CHECK: SimpleName@145..149
-- CHECK: ComponentConfiguration@165..204
-- CHECK: ComponentSpecification@169..178
-- CHECK: InstantiationList@169..171
-- CHECK: SimpleName@169..171
-- CHECK: SimpleName@174..178
-- CHECK: BindingIndication@179..194
-- CHECK: EntityAspect@183..194
-- CHECK: SimpleName@190..194
-- CHECK: ClosingName@220..221
