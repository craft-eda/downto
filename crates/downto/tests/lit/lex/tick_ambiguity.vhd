-- RUN: downto lex %s | FileCheck %s
-- The previous significant token decides, even across comments and lines.
x := a'b';
y := v /* note */ 'length;
z := g(
  'x', h'image('y'));
-- CHECK: Identifier a
-- CHECK-NEXT: Tick '
-- CHECK-NEXT: Identifier b
-- CHECK-NEXT: Tick '
-- CHECK-NEXT: Semicolon ;
-- CHECK: Identifier v
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Comment
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Tick '
-- CHECK-NEXT: Identifier length
-- CHECK: Identifier g
-- CHECK-NEXT: LeftParen (
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: CharacterLiteral 'x'
-- CHECK: Identifier h
-- CHECK-NEXT: Tick '
-- CHECK-NEXT: Identifier image
-- CHECK-NEXT: LeftParen (
-- CHECK-NEXT: CharacterLiteral 'y'
