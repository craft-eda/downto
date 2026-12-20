configuration c of top is
  for rtl
  end for;
end configuration c;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConfigurationDeclaration@0..67
-- CHECK-NEXT: Configuration@0..13 configuration
-- CHECK-NEXT: DefiningName@14..15
-- CHECK-NEXT: Identifier@14..15 c
-- CHECK-NEXT: Of@16..18 of
-- CHECK-NEXT: SimpleName@19..22
-- CHECK-NEXT: Identifier@19..22 top
-- CHECK-NEXT: Is@23..25 is
-- CHECK-NEXT: DeclarativePart@28..28
-- CHECK-NEXT: BlockConfiguration@28..46
-- CHECK-NEXT: For@28..31 for
-- CHECK-NEXT: BlockSpecification@32..35
-- CHECK-NEXT: SimpleName@32..35
-- CHECK-NEXT: Identifier@32..35 rtl
-- CHECK-NEXT: End@38..41 end
-- CHECK-NEXT: For@42..45 for
-- CHECK-NEXT: Semicolon@45..46 ;
-- CHECK-NEXT: End@47..50 end
-- CHECK-NEXT: Configuration@51..64 configuration
-- CHECK-NEXT: ClosingName@65..66
-- CHECK-NEXT: Identifier@65..66 c
-- CHECK-NEXT: Semicolon@66..67 ;
