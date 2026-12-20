-- Operator symbols in use clauses and attribute specifications must name operators,
-- and only functions may be named by operator symbols (LRM 4.2.1); DT0110.
-- RUN: not downto hir p.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 use work.pkg."foo"
-- CHECK-NEXT: 1 use work.pkg."+", work.pkg."xx"
-- CHECK-NEXT: 2 attribute a : integer
-- CHECK-NEXT: 3 attribute a of "qux" : function is 1
-- CHECK-NEXT: 4 attribute a of "and" : function is 2
-- CHECK-NEXT: 5 procedure "and"
-- CHECK-NEXT: 0 parameters
-- CHECK-NEXT: 0 constant x in : (subtype bit)
-- CHECK-NEXT: 6 function "and" return bit
-- CHECK-NEXT: 0 parameters
-- CHECK-NEXT: 0 constant x in : (subtype bit)
-- CHECK-NEXT: 1 constant y in : (subtype bit)
-- CHECK-NEXT: p.vhd:13..18: error[DT0110]: operator symbol "foo" does not name an operator
-- CHECK-NEXT: p.vhd:47..51: error[DT0110]: operator symbol "xx" does not name an operator
-- CHECK-NEXT: p.vhd:108..113: error[DT0110]: operator symbol "qux" does not name an operator
-- CHECK-NEXT: p.vhd:183..188: error[DT0110]: a procedure cannot be named by an operator symbol
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
use work.pkg."foo";
use work.pkg."+", work.pkg."xx";
package p is
  attribute a : integer;
  attribute a of "qux" : function is 1;
  attribute a of "and" : function is 2;
  procedure "and" (x : bit);
  function "and" (x, y : bit) return bit;
end package;
