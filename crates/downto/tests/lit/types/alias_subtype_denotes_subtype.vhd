-- An alias of a subtype denotes that subtype; it brings the operations of
-- its base type.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: alias work.p.nat : subtype std.standard.natural (base std.standard.integer)
-- CHECK-NEXT: brings "=" "/=" "<" "<=" ">" ">=" minimum maximum to_string "+" "-" "abs" "*" "/" "mod" "rem" "**"
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  alias nat is natural;
end;
