-- RUN: downto lex %s | FileCheck %s
-- Character literals in enumerations, aggregates and case choices.
type state is ('I', 'D', ''', ' ', '-');
process (c) begin
  case c is
    when 'a' | 'é' => r <= ('0', others => '1');
    when others => null;
  end case;
end process;
-- CHECK: Is is
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: LeftParen (
-- CHECK-NEXT: CharacterLiteral 'I'
-- CHECK-NEXT: Comma ,
-- CHECK: CharacterLiteral 'D'
-- CHECK: CharacterLiteral '''
-- CHECK: CharacterLiteral ' '
-- CHECK: CharacterLiteral '-'
-- CHECK-NEXT: RightParen )
-- CHECK: When when
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: CharacterLiteral 'a'
-- CHECK: Bar |
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: CharacterLiteral 'é'
-- CHECK: LeftParen (
-- CHECK-NEXT: CharacterLiteral '0'
-- CHECK: CharacterLiteral '1'
-- CHECK-NOT: Tick
-- CHECK: Null null
