-- RUN: downto lex %s | FileCheck %s
-- Relational operators and signal assignment share `<=`.
process (a, b) begin
  if a /= b and a >= b then
    y <= a <= b;
  elsif a<b or a>b or a=b then
    y <= '0';
  end if;
end process;
-- CHECK: NotEqual /=
-- CHECK: GreaterEqual >=
-- CHECK: Identifier y
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: LessEqual <=
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Identifier a
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: LessEqual <=
-- CHECK: Identifier a
-- CHECK-NEXT: Less <
-- CHECK-NEXT: Identifier b
-- CHECK: Identifier a
-- CHECK-NEXT: Greater >
-- CHECK-NEXT: Identifier b
-- CHECK: Identifier a
-- CHECK-NEXT: Equal =
-- CHECK-NEXT: Identifier b
