-- RUN: downto lex %s | FileCheck %s
-- Based literals in generics: bases 2 to 16, fractions and exponents.
entity uart is
  generic (
    BAUD_DIV : natural := 16#1B2#;
    MASK     : natural := 2#1111_0000#;
    PERMS    : natural := 8#755#;
    HALF     : real    := 2#0.1#;
    BIG      : real    := 16#F.F#E+2;
    SHIFTED  : natural := 2#1.1#e3;
    LOWER    : natural := 16#dead_beef#;
    BASE3    : natural := 3#210#
  );
end uart;
-- CHECK: BasedLiteral 16#1B2#
-- CHECK-NEXT: Semicolon ;
-- CHECK: BasedLiteral 2#1111_0000#
-- CHECK: BasedLiteral 8#755#
-- CHECK: BasedLiteral 2#0.1#
-- CHECK: BasedLiteral 16#F.F#E+2
-- CHECK: BasedLiteral 2#1.1#e3
-- CHECK: BasedLiteral 16#dead_beef#
-- CHECK: BasedLiteral 3#210#
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: RightParen )
