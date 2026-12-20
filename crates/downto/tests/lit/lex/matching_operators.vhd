-- RUN: downto lex %s | FileCheck %s
-- VHDL-2008 condition and matching relational operators.
architecture rtl of cmp is
begin
  eq <= a ?= b;  ne <= a ?/= b;
  lt <= a ?< b;  le <= a ?<= b;
  gt <= a ?> b;  ge <= a ?>= b;
  y  <= c when ??en else d;
  process (all) begin
    if sel?=x then null; end if;
  end process;
end architecture;
-- CHECK: MatchEqual ?=
-- CHECK: MatchNotEqual ?/=
-- CHECK: MatchLess ?<
-- CHECK: MatchLessEqual ?<=
-- CHECK: MatchGreater ?>
-- CHECK: MatchGreaterEqual ?>=
-- CHECK: When when
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Condition ??
-- CHECK-NEXT: Identifier en
-- CHECK: Process process
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: LeftParen (
-- CHECK-NEXT: All all
-- CHECK: Identifier sel
-- CHECK-NEXT: MatchEqual ?=
-- CHECK-NEXT: Identifier x
