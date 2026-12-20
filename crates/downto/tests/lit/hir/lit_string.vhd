-- Doubled quotation marks stand for one; percent signs may delimit a string.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype string) := "a\"b"
-- CHECK-NEXT: 1 constant b : (subtype string) := ""
-- CHECK-NEXT: 2 constant c : (subtype string) := "x%y"
-- CHECK-NEXT: 3 constant d : (subtype string) := "it's"
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : string := "a""b";
  constant b : string := "";
  constant c : string := %x%%y%;
  constant d : string := "it's";
end package;
