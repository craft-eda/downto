-- An alias of an implicit operation is an explicit declaration of the alias
-- designator; it is visible beside the operation it denotes.
-- RUN: downto types --overloads plus t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: alias work.p.plus : implicit "+" of std.standard.integer [std.standard.integer, std.standard.integer return std.standard.integer]
-- CHECK-NEXT: overloads plus
-- CHECK-NEXT: visible work.p.plus [std.standard.integer, std.standard.integer return std.standard.integer]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  alias plus is "+" [integer, integer return integer];
end;
