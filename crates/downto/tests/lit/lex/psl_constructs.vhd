-- RUN: downto lex %s | FileCheck %s
-- PSL declarations embedded in VHDL-2008 keep braces, brackets and keywords.
architecture formal of arb is
  default clock is rising_edge(clk);
  sequence req_ack is {req; [*1 to 3]; ack};
  property handshake is always (req |=> ack);
begin
  assert always {req} |-> {[*2]; done} report "slow";
  cover {req; ack[->1]};
  restrict {rst; not rst[+]};
end architecture;
-- CHECK: Default default
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Identifier clock
-- CHECK: Sequence sequence
-- CHECK: LeftBrace {
-- CHECK-NEXT: Identifier req
-- CHECK-NEXT: Semicolon ;
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: LeftBracket [
-- CHECK-NEXT: Star *
-- CHECK-NEXT: DecimalLiteral 1
-- CHECK: Property property
-- CHECK: Bar |
-- CHECK-NEXT: Arrow =>
-- CHECK: Assert assert
-- CHECK: Bar |
-- CHECK-NEXT: Minus -
-- CHECK-NEXT: Greater >
-- CHECK: Cover cover
-- CHECK: LeftBracket [
-- CHECK-NEXT: Minus -
-- CHECK-NEXT: Greater >
-- CHECK-NEXT: DecimalLiteral 1
-- CHECK-NEXT: RightBracket ]
-- CHECK: Restrict restrict
-- CHECK: LeftBracket [
-- CHECK-NEXT: Plus +
-- CHECK-NEXT: RightBracket ]
-- CHECK-NOT: Invalid
