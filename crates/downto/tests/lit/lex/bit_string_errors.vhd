-- RUN: not downto lex %s 2>&1 | FileCheck %s
-- Digits beyond the base, bad specifiers and misplaced underscores.
constant a : bit_vector := B"0102";
constant b : bit_vector := O"8";
constant c : bit_vector := D"1F";
constant d : bit_vector := 8Q"00";
constant e : bit_vector := X"_F";
constant f : bit_vector := X"F
constant ok : bit_vector := X"0";
-- CHECK: BitStringLiteral B"0102"
-- CHECK: BitStringLiteral O"8"
-- CHECK: BitStringLiteral D"1F"
-- CHECK: BitStringLiteral 8Q"00"
-- CHECK: BitStringLiteral X"_F"
-- CHECK: BitStringLiteral X"F
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Constant constant
-- CHECK: BitStringLiteral X"0"
-- CHECK: error[DT0013]: character is not valid for the bit string base
-- CHECK: error[DT0013]: character is not valid for the bit string base
-- CHECK: error[DT0013]: character is not valid for the bit string base
-- CHECK: error[DT0017]: invalid bit string base specifier
-- CHECK: error[DT0004]: invalid underscore in literal
-- CHECK: error[DT0014]: unterminated bit string literal
-- CHECK-NOT: error
