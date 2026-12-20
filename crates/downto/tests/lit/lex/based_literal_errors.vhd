-- RUN: not downto lex %s 2>&1 | FileCheck %s
-- Base range, digit range and closing delimiters are checked per literal.
constant a : natural := 1#0#;
constant b : natural := 17#10#;
constant c : natural := 2#1021#;
constant d : natural := 16#FG#;
constant e : natural := 16#FF;
constant f : natural := 16##;
constant g : natural := 16#F#3;
constant ok : natural := 16#FF#;
-- CHECK: BasedLiteral 1#0#
-- CHECK: BasedLiteral 17#10#
-- CHECK: BasedLiteral 2#1021#
-- CHECK: BasedLiteral 16#FG#
-- CHECK: BasedLiteral 16#FF
-- CHECK-NEXT: Semicolon ;
-- CHECK: BasedLiteral 16##
-- CHECK: BasedLiteral 16#F#
-- CHECK-NEXT: DecimalLiteral 3
-- CHECK: BasedLiteral 16#FF#
-- CHECK: error[DT0009]: base must be between 2 and 16
-- CHECK: error[DT0009]: base must be between 2 and 16
-- CHECK: error[DT0010]: digit is not valid for the base
-- CHECK: error[DT0010]: digit is not valid for the base
-- CHECK: error[DT0011]: based literal requires a closing '#'
-- CHECK: error[DT0011]: based literal requires digits
-- CHECK: error[DT0012]: separator required
-- CHECK-NOT: error
