-- A type on a cycle through an incomplete type (LRM 5.4.2) as the actual
-- of a generic type (LRM 6.5.7.2). The cycle is reported once, as DT0306
-- at the use of the incomplete type; the actual and the declarations it
-- denotes report nothing more, and no expression is typed as an error.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.gq package t.vhd
-- CHECK-NEXT: work.p package t.vhd
-- CHECK-NEXT:   81..87 0 to 1 : std.standard.integer range
-- CHECK-NEXT:   81..82 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   86..87 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   114..120 0 to 1 : std.standard.integer range
-- CHECK-NEXT:   114..115 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   119..120 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: t.vhd:92..93: error[DT0306]: type a is incomplete here: before its full declaration it may only be the designated type of an access type
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gq is
  generic (type t);
end;
package p is
  type a;
  type b is array (0 to 1) of a;
  type a is array (0 to 1) of b;
  package i is new work.gq generic map (t => a);
end;
