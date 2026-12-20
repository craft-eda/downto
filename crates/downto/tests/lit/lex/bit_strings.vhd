-- RUN: downto lex %s | FileCheck %s
-- VHDL-93 bit string literals with B, O, X and the 2008 D specifier.
constant a : bit_vector := B"1010_0101";
constant b : bit_vector := o"777";
constant c : bit_vector := X"DEAD_beef";
constant d : bit_vector := 12D"4095";
constant e : bit_vector := x"";
-- CHECK: BitStringLiteral B"1010_0101"
-- CHECK-NEXT: Semicolon ;
-- CHECK: BitStringLiteral o"777"
-- CHECK: BitStringLiteral X"DEAD_beef"
-- CHECK: BitStringLiteral 12D"4095"
-- CHECK: BitStringLiteral x""
