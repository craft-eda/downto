-- Character literals keep their graphic character.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype character) := 'a'
-- CHECK-NEXT: 1 constant b : (subtype character) := '''
-- CHECK-NEXT: 2 constant c : (subtype character) := ' '
-- CHECK-NEXT: 3 constant d : (subtype character) := 'A'
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : character := 'a';
  constant b : character := ''';
  constant c : character := ' ';
  constant d : character := 'A';
end package;
