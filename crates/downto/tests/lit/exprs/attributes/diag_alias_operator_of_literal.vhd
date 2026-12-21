-- An operator symbol alias designator must denote a function (LRM 6.6.1).
-- Both reference tools accept this.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: t.vhd:51..56: error[DT0333]: alias "and" must denote a function, not a literal
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type color is (red, green);
  alias "and" is red [return color];
end;
