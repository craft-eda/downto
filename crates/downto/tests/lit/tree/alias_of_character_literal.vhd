package p is
  alias c is 'x' [return character];
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: error[
-- CHECK: AliasDeclaration@15..49
-- CHECK-NEXT: Alias@15..20 alias
-- CHECK-NEXT: DefiningName@21..22
-- CHECK-NEXT: Identifier@21..22 c
-- CHECK-NEXT: Is@23..25 is
-- CHECK-NEXT: SimpleName@26..29
-- CHECK-NEXT: CharacterLiteral@26..29 'x'
-- CHECK-NEXT: Signature@30..48
-- CHECK-NOT: error[
