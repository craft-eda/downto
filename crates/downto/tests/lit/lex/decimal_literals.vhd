-- RUN: downto lex %s | FileCheck %s
-- Integer and real decimal literals with underscores and exponents.
entity timer is
  generic (
    CLK_HZ   : natural := 100_000_000;
    PERIOD   : real    := 1.0E-8;
    SCALE    : real    := 3.141_592_653;
    DEPTH    : natural := 1E3;
    MAX_LOAD : natural := 2e+4
  );
end entity;
-- CHECK: Identifier CLK_HZ
-- CHECK: DecimalLiteral 100_000_000
-- CHECK: DecimalLiteral 1.0E-8
-- CHECK: DecimalLiteral 3.141_592_653
-- CHECK: DecimalLiteral 1E3
-- CHECK-NEXT: Semicolon ;
-- CHECK: DecimalLiteral 2e+4
-- CHECK-NOT: Plus
-- CHECK: RightParen )
