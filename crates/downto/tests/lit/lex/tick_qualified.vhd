-- RUN: downto lex %s | FileCheck %s
-- Qualified expressions whose operand is a character literal.
c := character'('a');
s := t'('1');
u := unsigned'(x"FF");
w := string'("ab") & character'(''');
-- After `all` the apostrophe is a tick, so `'('` is not a character literal.
r := buf.all'('1');
-- CHECK: Identifier character
-- CHECK-NEXT: Tick '
-- CHECK-NEXT: LeftParen (
-- CHECK-NEXT: CharacterLiteral 'a'
-- CHECK-NEXT: RightParen )
-- CHECK: Identifier t
-- CHECK-NEXT: Tick '
-- CHECK-NEXT: LeftParen (
-- CHECK-NEXT: CharacterLiteral '1'
-- CHECK: Identifier unsigned
-- CHECK-NEXT: Tick '
-- CHECK-NEXT: LeftParen (
-- CHECK-NEXT: BitStringLiteral x"FF"
-- CHECK: Identifier string
-- CHECK-NEXT: Tick '
-- CHECK-NEXT: LeftParen (
-- CHECK-NEXT: StringLiteral "ab"
-- CHECK: Identifier character
-- CHECK-NEXT: Tick '
-- CHECK-NEXT: LeftParen (
-- CHECK-NEXT: CharacterLiteral '''
-- CHECK-NEXT: RightParen )
-- CHECK: All all
-- CHECK-NEXT: Tick '
-- CHECK-NEXT: LeftParen (
-- CHECK-NEXT: CharacterLiteral '1'
-- CHECK-NEXT: RightParen )
