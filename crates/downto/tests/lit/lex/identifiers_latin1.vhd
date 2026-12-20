-- RUN: downto lex %s | FileCheck %s
-- Latin-1 letters are VHDL letters; the input is UTF-8.
package Größen is
  constant Länge : natural := 8;
  constant façade_ÿ : natural := Länge;
end package;
-- CHECK: Package package
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Identifier Größen
-- CHECK: Constant constant
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Identifier Länge
-- CHECK: Identifier façade_ÿ
-- CHECK: Identifier Länge
-- CHECK-NEXT: Semicolon ;
