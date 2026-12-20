configuration c of top is
  constant k : integer := 1;
  for rtl end for;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ConfigurationDeclaration@0..78
-- CHECK-NEXT: Configuration@0..13 configuration
-- CHECK-NEXT: DefiningName@14..15
-- CHECK-NEXT: Identifier@14..15 c
-- CHECK-NEXT: Of@16..18 of
-- CHECK-NEXT: SimpleName@19..22
-- CHECK-NEXT: Identifier@19..22 top
-- CHECK-NEXT: Is@23..25 is
-- CHECK-NEXT: DeclarativePart@28..54
-- CHECK-NEXT: ConstantDeclaration@28..54
-- CHECK-NEXT: Constant@28..36 constant
-- CHECK-NEXT: IdentifierList@37..38
-- CHECK-NEXT: DefiningName@37..38
-- CHECK-NEXT: Identifier@37..38 k
-- CHECK-NEXT: Colon@39..40 :
-- CHECK-NEXT: SubtypeIndication@41..48
-- CHECK-NEXT: SimpleName@41..48
-- CHECK-NEXT: Identifier@41..48 integer
-- CHECK-NEXT: Assign@49..51 :=
-- CHECK-NEXT: Literal@52..53
-- CHECK-NEXT: DecimalLiteral@52..53 1
-- CHECK-NEXT: Semicolon@53..54 ;
-- CHECK-NEXT: BlockConfiguration@57..73
-- CHECK-NEXT: For@57..60 for
-- CHECK-NEXT: BlockSpecification@61..64
-- CHECK-NEXT: SimpleName@61..64
-- CHECK-NEXT: Identifier@61..64 rtl
-- CHECK-NEXT: End@65..68 end
-- CHECK-NEXT: For@69..72 for
-- CHECK-NEXT: Semicolon@72..73 ;
-- CHECK-NEXT: End@74..77 end
-- CHECK-NEXT: Semicolon@77..78 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:28..36: error[DT0107]: declaration is not allowed in this declarative region
-- CHECK-NOT: error[
